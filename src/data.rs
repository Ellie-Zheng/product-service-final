use crate::model::Product;
use crate::configuration::Settings;

// Replace the Pet Store catalog with four electronics products from the CST8916 ShopStream project.
// Convert the original CAD cents to dollar amounts; the two frontends serve the SVG images.
pub fn fetch_products(_settings: &Settings) -> Vec<Product> {
    vec![
        Product {
            id: 1,
            name: "UltraBook Pro".to_string(),
            price: 999.00,
            description: "Big ideas, small footprint. A slim, capable notebook for your desk, your bag, and wherever work takes you.".to_string(),
            image: "/laptop.svg".to_string()
        },
        Product {
            id: 2,
            name: "SmartWatch X".to_string(),
            price: 249.99,
            description: "A good day starts here. Keep your daily essentials close with a bright display and a comfortable everyday strap.".to_string(),
            image: "/watch.svg".to_string()
        },
        Product {
            id: 3,
            name: "Pocket Camera".to_string(),
            price: 349.50,
            description: "For the moments between plans. An easy-to-carry camera that makes room for a different point of view.".to_string(),
            image: "/camera.svg".to_string()
        },
        Product {
            id: 4,
            name: "NoiseFree Buds".to_string(),
            price: 129.00,
            description: "Your own little soundtrack. Comfortable wireless headphones for focused mornings and long-way-home afternoons.".to_string(),
            image: "/headphones.svg".to_string()
        },
    ]
}
