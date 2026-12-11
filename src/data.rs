use crate::model::Product;
use crate::configuration::Settings;

pub fn fetch_products(_settings: &Settings) -> Vec<Product> {
    vec![
        Product {
            id: 1,
            name: "Northlight 14\" Ultrabook Laptop".to_string(),
            price: 1099.99,
            description: "Lightweight 14-inch laptop with 16 GB RAM, 512 GB SSD and all-day battery life for school, work and streaming.".to_string(),
            image: "/images/laptop.png".to_string()
        },
        Product {
            id: 2,
            name: "ClearView 27\" 4K Monitor".to_string(),
            price: 429.99,
            description: "27-inch 4K IPS monitor with sharp, accurate colour and USB-C, so one cable charges your laptop and drives the display.".to_string(),
            image: "/images/monitor.png".to_string()
        },
        Product {
            id: 3,
            name: "Lumen 55\" 4K Smart TV".to_string(),
            price: 649.99,
            description: "55-inch 4K HDR smart TV with built-in streaming apps and voice remote. Ready for movies, sports and games.".to_string(),
            image: "/images/tv.png".to_string()
        },
        Product {
            id: 4,
            name: "QuietWave Noise-Cancelling Headphones".to_string(),
            price: 349.99,
            description: "Over-ear wireless headphones with active noise cancelling, 30-hour battery and a built-in mic for calls.".to_string(),
            image: "/images/headphones.png".to_string()
        },
        Product {
            id: 5,
            name: "BoomBox Mini Bluetooth Speaker".to_string(),
            price: 129.99,
            description: "Portable, water-resistant speaker with deep bass and 12 hours of playtime. Pairs with any phone in seconds.".to_string(),
            image: "/images/speaker.png".to_string()
        },
        Product {
            id: 6,
            name: "Pulse X 128 GB Smartphone".to_string(),
            price: 899.99,
            description: "6.1-inch smartphone with a dual camera, 128 GB storage and fast charging. Unlocked for all Canadian carriers.".to_string(),
            image: "/images/phone.png".to_string()
        },
        Product {
            id: 7,
            name: "SlateTab 11\" Tablet".to_string(),
            price: 449.99,
            description: "11-inch tablet for reading, drawing and video calls, with 128 GB storage and up to 10 hours of battery life.".to_string(),
            image: "/images/tablet.png".to_string()
        },
        Product {
            id: 8,
            name: "FitTrack Smartwatch".to_string(),
            price: 279.99,
            description: "Fitness smartwatch with heart-rate tracking, GPS, sleep tracking and notifications from your phone.".to_string(),
            image: "/images/watch.png".to_string()
        },
        Product {
            id: 9,
            name: "SnapPro Mirrorless Camera Kit".to_string(),
            price: 1199.99,
            description: "24 MP mirrorless camera with a 15-45 mm lens, 4K video and a flip screen for vlogging.".to_string(),
            image: "/images/camera.png".to_string()
        },
        Product {
            id: 10,
            name: "MeshLink Wi-Fi 6 Router".to_string(),
            price: 189.99,
            description: "Dual-band Wi-Fi 6 router that covers a whole home, with an easy app setup and parental controls.".to_string(),
            image: "/images/router.png".to_string()
        }
    ]
}