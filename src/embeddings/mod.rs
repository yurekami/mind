pub mod openai;

use std::io::Cursor;

/// Embedder wraps an optional OpenAI client for text embedding
pub struct Embedder {
    client: Option<openai::OpenAiClient>,
}

impl Embedder {
    pub fn new(api_key: Option<String>) -> Self {
        let client = api_key.map(|key| openai::OpenAiClient::new(key));
        Self { client }
    }

    pub async fn embed(&self, text: &str) -> Option<Vec<f32>> {
        match &self.client {
            Some(client) => client.embed(text).await.ok(),
            None => None,
        }
    }

    pub fn is_available(&self) -> bool {
        self.client.is_some()
    }
}

/// Convert f32 embedding vector to bytes (little-endian)
pub fn embedding_to_bytes(embedding: &[f32]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(embedding.len() * 4);
    for &value in embedding {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes
}

/// Convert bytes back to f32 embedding vector
pub fn bytes_to_embedding(bytes: &[u8]) -> Vec<f32> {
    let mut embedding = Vec::with_capacity(bytes.len() / 4);
    let mut cursor = Cursor::new(bytes);

    while cursor.position() < bytes.len() as u64 {
        let pos = cursor.position() as usize;
        if pos + 4 <= bytes.len() {
            let chunk: [u8; 4] = [
                bytes[pos],
                bytes[pos + 1],
                bytes[pos + 2],
                bytes[pos + 3],
            ];
            embedding.push(f32::from_le_bytes(chunk));
            cursor.set_position((pos + 4) as u64);
        } else {
            break;
        }
    }

    embedding
}

/// Compute cosine similarity between two vectors
/// Returns value in range [-1, 1] where 1 = identical direction
pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() || a.is_empty() {
        return 0.0;
    }

    let dot_product: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let magnitude_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let magnitude_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

    if magnitude_a == 0.0 || magnitude_b == 0.0 {
        return 0.0;
    }

    dot_product / (magnitude_a * magnitude_b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_embedding_bytes_roundtrip() {
        let embedding = vec![0.1, 0.2, 0.3, -0.5];
        let bytes = embedding_to_bytes(&embedding);
        let recovered = bytes_to_embedding(&bytes);

        assert_eq!(embedding.len(), recovered.len());
        for (a, b) in embedding.iter().zip(recovered.iter()) {
            assert!((a - b).abs() < 0.0001);
        }
    }

    #[test]
    fn test_cosine_similarity() {
        let a = vec![1.0, 0.0, 0.0];
        let b = vec![1.0, 0.0, 0.0];
        assert!((cosine_similarity(&a, &b) - 1.0).abs() < 0.0001);

        let a = vec![1.0, 0.0, 0.0];
        let b = vec![-1.0, 0.0, 0.0];
        assert!((cosine_similarity(&a, &b) + 1.0).abs() < 0.0001);

        let a = vec![1.0, 0.0, 0.0];
        let b = vec![0.0, 1.0, 0.0];
        assert!(cosine_similarity(&a, &b).abs() < 0.0001);
    }
}
