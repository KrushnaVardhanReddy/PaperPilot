use crate::document::LopdfDocument;
use lopdf::{Document, Object};
use paperpilot_core::error::{OperationResult, PdfError};
use paperpilot_core::traits::{PdfDocument, PdfOperation};
use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;

pub struct MergeOperation {
    pub paths: Vec<PathBuf>,
}

impl MergeOperation {
    pub fn new(paths: Vec<PathBuf>) -> Self {
        Self { paths }
    }

    fn materialize_inherited_page_attributes(
        doc: &mut Document,
        page_id: lopdf::ObjectId,
    ) -> OperationResult<()> {
        let mut media_box: Option<Object> = None;
        let mut crop_box: Option<Object> = None;
        let mut rotate: Option<Object> = None;
        let mut resources: Option<Object> = None;
        let mut next_parent: Option<lopdf::ObjectId> = None;

        if let Ok(Object::Dictionary(page_dict)) = doc.get_object(page_id) {
            media_box = page_dict.get(b"MediaBox").ok().cloned();
            crop_box = page_dict.get(b"CropBox").ok().cloned();
            rotate = page_dict.get(b"Rotate").ok().cloned();
            resources = page_dict.get(b"Resources").ok().cloned();
            next_parent = page_dict
                .get(b"Parent")
                .ok()
                .and_then(|o| o.as_reference().ok());
        }

        let mut visited = HashSet::new();
        visited.insert(page_id);

        while let Some(parent_id) = next_parent {
            if !visited.insert(parent_id) {
                return Err(PdfError::ParseError(format!(
                    "Cycle detected in /Parent chain at object {:?}",
                    parent_id
                )));
            }

            if let Ok(Object::Dictionary(parent_dict)) = doc.get_object(parent_id) {
                if media_box.is_none() {
                    media_box = parent_dict.get(b"MediaBox").ok().cloned();
                }
                if crop_box.is_none() {
                    crop_box = parent_dict.get(b"CropBox").ok().cloned();
                }
                if rotate.is_none() {
                    rotate = parent_dict.get(b"Rotate").ok().cloned();
                }
                if resources.is_none() {
                    resources = parent_dict.get(b"Resources").ok().cloned();
                }
                next_parent = parent_dict
                    .get(b"Parent")
                    .ok()
                    .and_then(|o| o.as_reference().ok());
            } else {
                break;
            }
        }

        if rotate.is_none() {
            rotate = Some(Object::Integer(0));
        }
        if crop_box.is_none() {
            if let Some(ref mb) = media_box {
                crop_box = Some(mb.clone());
            }
        }

        if let Ok(Object::Dictionary(page_dict)) = doc.get_object_mut(page_id) {
            if !page_dict.has(b"MediaBox") {
                if let Some(val) = media_box {
                    page_dict.set("MediaBox", val);
                }
            }
            if !page_dict.has(b"CropBox") {
                if let Some(val) = crop_box {
                    page_dict.set("CropBox", val);
                }
            }
            if !page_dict.has(b"Rotate") {
                if let Some(val) = rotate {
                    page_dict.set("Rotate", val);
                }
            }
            if !page_dict.has(b"Resources") {
                if let Some(val) = resources {
                    page_dict.set("Resources", val);
                }
            }
        }

        Ok(())
    }

    /// Merge an in-memory `lopdf::Document` into `base`, returning the number of pages added.
    pub fn merge_document(base: &mut Document, mut other_doc: Document) -> OperationResult<usize> {
        other_doc.renumber_objects();

        let max_id = base.max_id;

        let mut new_objects = BTreeMap::new();
        for (old_id, mut object) in other_doc.objects.clone() {
            let new_id = (old_id.0 + max_id, old_id.1);

            Self::adjust_references(&mut object, max_id);
            new_objects.insert(new_id, object);
        }

        base.objects.extend(new_objects);
        base.max_id = base.objects.keys().map(|k| k.0).max().unwrap_or(0);

        let pages = other_doc.get_pages();
        let pages_id = if let Some(id) = base
            .catalog()
            .ok()
            .and_then(|c| c.get(b"Pages").ok())
            .and_then(|p| p.as_reference().ok())
        {
            id
        } else {
            let new_pages_id = base.add_object(Object::Dictionary(lopdf::Dictionary::from_iter(
                vec![
                    (b"Type".to_vec(), Object::Name(b"Pages".to_vec())),
                    (b"Kids".to_vec(), Object::Array(vec![])),
                    (b"Count".to_vec(), Object::Integer(0)),
                ],
            )));
            if let Ok(catalog) = base.catalog_mut() {
                catalog.set("Pages", Object::Reference(new_pages_id));
            } else {
                let new_catalog_id =
                    base.add_object(Object::Dictionary(lopdf::Dictionary::from_iter(vec![
                        (b"Type".to_vec(), Object::Name(b"Catalog".to_vec())),
                        (b"Pages".to_vec(), Object::Reference(new_pages_id)),
                    ])));
                base.trailer
                    .set("Root", Object::Reference(new_catalog_id));
            }
            new_pages_id
        };

        let inheritable_keys: [&[u8]; 4] = [b"MediaBox", b"CropBox", b"Resources", b"Rotate"];

        let mut added = 0;
        for (_, page_id) in pages {
            added += 1;
            let adjusted_page_id = (page_id.0 + max_id, page_id.1);

            // Copy inherited page attributes from the source Pages tree before reparenting
            let mut inherited: Vec<(&[u8], Object)> = Vec::new();
            if let Ok(Object::Dictionary(page_dict)) = base.get_object(adjusted_page_id) {
                let mut missing: Vec<&[u8]> = inheritable_keys
                    .iter()
                    .copied()
                    .filter(|k| !page_dict.has(*k))
                    .collect();
                let mut parent_ref = page_dict
                    .get(b"Parent")
                    .ok()
                    .and_then(|o| o.as_reference().ok());
                while !missing.is_empty() {
                    let Some(pid) = parent_ref else {
                        break;
                    };
                    let Ok(Object::Dictionary(parent_dict)) = base.get_object(pid) else {
                        break;
                    };
                    missing.retain(|&k| {
                        if let Ok(val) = parent_dict.get(k) {
                            inherited.push((k, val.clone()));
                            false
                        } else {
                            true
                        }
                    });
                    parent_ref = parent_dict
                        .get(b"Parent")
                        .ok()
                        .and_then(|o| o.as_reference().ok());
                }
            }

            let kids_ref = base
                .get_object(pages_id)
                .ok()
                .and_then(|o| o.as_dict().ok())
                .and_then(|d| d.get(b"Kids").ok())
                .and_then(|k| k.as_reference().ok());

            if let Some(kids_id) = kids_ref {
                if let Ok(Object::Array(kids)) = base.get_object_mut(kids_id) {
                    kids.push(Object::Reference(adjusted_page_id));
                }
                if let Ok(Object::Dictionary(dict)) = base.get_object_mut(pages_id) {
                    if let Ok(Object::Integer(count)) = dict.get_mut(b"Count") {
                        *count += 1;
                    }
                }
            } else if let Ok(Object::Dictionary(dict)) = base.get_object_mut(pages_id) {
                if let Ok(Object::Array(kids)) = dict.get_mut(b"Kids") {
                    kids.push(Object::Reference(adjusted_page_id));
                }
                if let Ok(Object::Integer(count)) = dict.get_mut(b"Count") {
                    *count += 1;
                }
            }

            Self::materialize_inherited_page_attributes(base, adjusted_page_id)?;

            if let Ok(Object::Dictionary(dict)) = base.get_object_mut(adjusted_page_id) {
                for (k, v) in inherited {
                    dict.set(k, v);
                }
                dict.set("Parent", Object::Reference(pages_id));
            }
        }

        Ok(added)
    }
}

impl PdfOperation for MergeOperation {
    fn execute(&self, document: &mut dyn PdfDocument) -> OperationResult<()> {
        let lopdf_doc = document
            .as_any_mut()
            .downcast_mut::<LopdfDocument>()
            .ok_or_else(|| {
                PdfError::UnsupportedOperation("Document must be a LopdfDocument".to_string())
            })?;

        let mut total_combined_pages = 0;
        tracing::debug!(
            target: "paperpilot_pdf::merge",
            input_files_count = self.paths.len(),
            "Starting pdf_merge operation"
        );

        for path in &self.paths {
            let mut other_doc =
                Document::load(path).map_err(|e| PdfError::ParseError(e.to_string()))?;

            other_doc.renumber_objects();

            let max_id = lopdf_doc.inner.max_id;

            let mut new_objects = BTreeMap::new();
            for (old_id, mut object) in other_doc.objects.clone() {
                let new_id = (old_id.0 + max_id, old_id.1);

                Self::adjust_references(&mut object, max_id);
                new_objects.insert(new_id, object);
            }

            lopdf_doc.inner.objects.extend(new_objects);
            lopdf_doc.inner.max_id = lopdf_doc
                .inner
                .objects
                .keys()
                .map(|k| k.0)
                .max()
                .unwrap_or(0);

            let pages = other_doc.get_pages();

            let catalog_id = lopdf_doc
                .inner
                .trailer
                .get(b"Root")
                .and_then(|root| root.as_reference())
                .ok();
            let pages_id = match catalog_id {
                Some(catalog_id) => {
                    let catalog = lopdf_doc.inner.get_object(catalog_id).unwrap();
                    if let Object::Dictionary(dict) = catalog {
                        if let Ok(pages) = dict.get(b"Pages") {
                            pages
                                .as_reference()
                                .unwrap_or((lopdf_doc.inner.max_id + 1, 0))
                        } else {
                            (lopdf_doc.inner.max_id + 1, 0)
                        }
                    } else {
                        (lopdf_doc.inner.max_id + 1, 0)
                    }
                }
                None => (lopdf_doc.inner.max_id + 1, 0),
            };

            if !lopdf_doc.inner.objects.contains_key(&pages_id) {
                lopdf_doc.inner.max_id += 1;
                lopdf_doc.inner.objects.insert(
                    pages_id,
                    Object::Dictionary(lopdf::Dictionary::from_iter(vec![
                        (b"Type".to_vec(), Object::Name(b"Pages".to_vec())),
                        (b"Count".to_vec(), Object::Integer(0)),
                        (b"Kids".to_vec(), Object::Array(vec![])),
                    ])),
                );

                if let Some(catalog_id) = catalog_id {
                    if let Ok(Object::Dictionary(dict)) = lopdf_doc.inner.get_object_mut(catalog_id)
                    {
                        dict.set("Pages", Object::Reference(pages_id));
                    }
                } else {
                    let new_catalog_id = (lopdf_doc.inner.max_id + 1, 0);
                    lopdf_doc.inner.max_id += 1;
                    lopdf_doc.inner.objects.insert(
                        new_catalog_id,
                        Object::Dictionary(lopdf::Dictionary::from_iter(vec![
                            (b"Type".to_vec(), Object::Name(b"Catalog".to_vec())),
                            (b"Pages".to_vec(), Object::Reference(pages_id)),
                        ])),
                    );
                    lopdf_doc
                        .inner
                        .trailer
                        .set("Root", Object::Reference(new_catalog_id));
                }
            }

            for (_, page_id) in pages {
                total_combined_pages += 1;
                let adjusted_page_id = (page_id.0 + max_id, page_id.1);

                Self::materialize_inherited_page_attributes(&mut lopdf_doc.inner, adjusted_page_id)?;

                let pages_obj = lopdf_doc.inner.get_object_mut(pages_id).unwrap();
                if let Object::Dictionary(dict) = pages_obj {
                    if let Ok(Object::Array(kids)) = dict.get_mut(b"Kids") {
                        kids.push(Object::Reference(adjusted_page_id));
                    }
                    if let Ok(Object::Integer(count)) = dict.get_mut(b"Count") {
                        *count += 1;
                    }
                }

                if let Ok(Object::Dictionary(dict)) =
                    lopdf_doc.inner.get_object_mut(adjusted_page_id)
                {
                    dict.set("Parent", Object::Reference(pages_id));
                }
            }
        }

        tracing::debug!(
            target: "paperpilot_pdf::merge",
            combined_page_count = total_combined_pages,
            "Finished pdf_merge operation"
        );

        Ok(())
    }
}

impl MergeOperation {
    fn adjust_references(object: &mut Object, offset: u32) {
        match object {
            Object::Reference(id) => {
                id.0 += offset;
            }
            Object::Array(arr) => {
                for obj in arr.iter_mut() {
                    Self::adjust_references(obj, offset);
                }
            }
            Object::Dictionary(dict) => {
                for (_, obj) in dict.iter_mut() {
                    Self::adjust_references(obj, offset);
                }
            }
            Object::Stream(stream) => {
                for (_, obj) in stream.dict.iter_mut() {
                    Self::adjust_references(obj, offset);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::LopdfDocument;
    use lopdf::Dictionary;
    use tempfile::tempdir;

    #[test]
    fn test_merge_operation() {
        let dir = tempdir().unwrap();
        let path1 = dir.path().join("doc1.pdf");
        let path2 = dir.path().join("doc2.pdf");

        let mut d1 = Document::with_version("1.5");
        let pages_id1 = d1.new_object_id();
        d1.objects.insert(
            pages_id1,
            Object::Dictionary(Dictionary::from_iter(vec![
                (b"Type".to_vec(), Object::Name(b"Pages".to_vec())),
                (b"Count".to_vec(), Object::Integer(0)),
                (b"Kids".to_vec(), Object::Array(vec![])),
            ])),
        );
        let root_id1 = d1.new_object_id();
        d1.objects.insert(
            root_id1,
            Object::Dictionary(Dictionary::from_iter(vec![
                (b"Type".to_vec(), Object::Name(b"Catalog".to_vec())),
                (b"Pages".to_vec(), Object::Reference(pages_id1)),
            ])),
        );
        d1.trailer.set("Root", Object::Reference(root_id1));
        d1.save(&path1).unwrap();

        let mut d2 = Document::with_version("1.5");
        let pages_id2 = d2.new_object_id();
        d2.objects.insert(
            pages_id2,
            Object::Dictionary(Dictionary::from_iter(vec![
                (b"Type".to_vec(), Object::Name(b"Pages".to_vec())),
                (b"Count".to_vec(), Object::Integer(0)),
                (b"Kids".to_vec(), Object::Array(vec![])),
            ])),
        );
        let root_id2 = d2.new_object_id();
        d2.objects.insert(
            root_id2,
            Object::Dictionary(Dictionary::from_iter(vec![
                (b"Type".to_vec(), Object::Name(b"Catalog".to_vec())),
                (b"Pages".to_vec(), Object::Reference(pages_id2)),
            ])),
        );
        d2.trailer.set("Root", Object::Reference(root_id2));
        d2.save(&path2).unwrap();

        let mut main_doc = LopdfDocument::new();

        let merge_op = MergeOperation::new(vec![path1.clone(), path2.clone()]);

        let result = merge_op.execute(&mut main_doc);
        assert!(result.is_ok());
    }
}
