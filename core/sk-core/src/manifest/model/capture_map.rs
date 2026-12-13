use serde::de::{DeserializeSeed, Error as _, IntoDeserializer, MapAccess};
use serde_json::value::RawValue;
use std::collections::HashMap;

pub(crate) struct CaptureMap<'a, 'de, A> {
    pub(crate) inner: A,
    pub(crate) key: Option<String>,
    pub(crate) spans: &'a mut HashMap<String, &'de RawValue>,
}

impl<A> CaptureMap<'_, '_, A> {
    const STREAMED_SECTIONS: [&'static str; 5] = [
        "nodes",
        "timelines",
        "scene",
        "bindingsGraph",
        "renderSettings",
    ];
}

impl<'de, A: MapAccess<'de>> MapAccess<'de> for CaptureMap<'_, 'de, A> {
    type Error = A::Error;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, A::Error> {
        let Some(key) = self.inner.next_key::<String>()? else {
            return Ok(None);
        };
        let value = seed.deserialize(key.as_str().into_deserializer())?;
        self.key = Some(key);
        Ok(Some(value))
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value, A::Error> {
        let key = self
            .key
            .take()
            .ok_or_else(|| A::Error::custom("manifest value without a key"))?;
        if Self::STREAMED_SECTIONS.contains(&key.as_str()) {
            return self.inner.next_value_seed(seed);
        }
        let span: &'de RawValue = self.inner.next_value()?;
        let value = seed
            .deserialize(&mut serde_json::Deserializer::from_str(span.get()))
            .map_err(A::Error::custom)?;
        self.spans.insert(key, span);
        Ok(value)
    }

    fn size_hint(&self) -> Option<usize> {
        self.inner.size_hint()
    }
}
