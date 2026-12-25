use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct ProductImages {
    #[env("PRODUCT_IMAGE_STORAGE_PATH", default = "storage/app/product-images")]
    pub storage_path: String,

    #[env("PRODUCT_IMAGE_MAX_SIZE_MB", default = 5)]
    pub max_size_mb: u64,

    #[env("PRODUCT_IMAGE_MAX_COUNT", default = 8)]
    pub max_count: usize,

    #[env("PRODUCT_IMAGE_MAX_INPUT_DIMENSION", default = 4096)]
    pub max_input_dimension: u32,

    #[env("PRODUCT_IMAGE_MAX_DIMENSION", default = 1200)]
    pub max_dimension: u32,

    #[env("PRODUCT_IMAGE_THUMBNAIL_DIMENSION", default = 400)]
    pub thumbnail_dimension: u32,

    #[env("PRODUCT_IMAGE_WEBP_QUALITY", default = 80)]
    pub webp_quality: u8,

    #[env("PRODUCT_IMAGE_MAX_STORAGE_MB", default = 2048)]
    pub max_storage_mb: u64,

    #[env("PUBLIC_BASE_URL", default = "http://localhost:8080")]
    pub public_base_url: String,
}

impl ProductImages {
    pub fn validate(&self, local_environment: bool) {
        assert!(
            !self.storage_path.trim().is_empty()
                && !std::path::Path::new(&self.storage_path)
                    .components()
                    .any(|component| component == std::path::Component::ParentDir),
            "PRODUCT_IMAGE_STORAGE_PATH must be nonempty and must not contain parent-directory components"
        );
        assert!(
            (1..=16).contains(&self.max_size_mb),
            "PRODUCT_IMAGE_MAX_SIZE_MB must be between 1 and 16"
        );
        assert!(
            (1..=64).contains(&self.max_count)
                && self.max_input_dimension > 0
                && self.max_dimension > 0
                && self.thumbnail_dimension > 0
                && self.max_dimension <= self.max_input_dimension
                && self.thumbnail_dimension <= self.max_dimension,
            "Product image count must be between 1 and 64 and dimensions must be within the input dimension limit"
        );
        assert!(
            self.webp_quality <= 100,
            "PRODUCT_IMAGE_WEBP_QUALITY must be between 0 and 100"
        );
        assert!(
            self.max_storage_mb > 0,
            "PRODUCT_IMAGE_MAX_STORAGE_MB must be greater than zero"
        );

        let base = url::Url::parse(&self.public_base_url).expect("PUBLIC_BASE_URL must be a valid origin");
        let local = matches!(base.host_str(), Some("localhost" | "127.0.0.1" | "::1"));
        let origin = base.origin().ascii_serialization();
        assert!(
            base.username().is_empty()
                && base.password().is_none()
                && base.path() == "/"
                && base.query().is_none()
                && base.fragment().is_none()
                && origin != "null"
                && (base.scheme() == "https" || (local_environment && local && base.scheme() == "http")),
            "PUBLIC_BASE_URL must be an HTTPS origin (HTTP is allowed for localhost)"
        );
        assert!(
            origin.len() + "/api/images/products/".len() + 47 <= 255,
            "PUBLIC_BASE_URL is too long to fit product image URLs in articles.image_url"
        );
    }
}
