#[cfg(target_arch = "wasm32")]
mod tests {
    use crate::{Graph, GraphDType, Viewport};
    use wasm_bindgen_test::*;

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    fn test_graph_new() {
        let graph = Graph::new();
        assert_eq!(graph.size(), (800, 450));
        assert_eq!(graph.line_anchor(), None);
        assert_eq!(graph.line_slope(), None);
    }

    #[wasm_bindgen_test]
    fn test_set_points() {
        let mut graph = Graph::new();
        graph.set_points(vec![0.0, 1.0, 2.0], vec![0.0, 1.0, 4.0]);

        match graph.line() {
            GraphDType::Points(x, y) => {
                assert_eq!(x.as_slice(), &[0.0, 1.0, 2.0]);
                assert_eq!(y.as_slice(), &[0.0, 1.0, 4.0]);
            }
            _ => panic!("Expected Points variant"),
        }
    }

    #[wasm_bindgen_test]
    fn test_set_straight_line() {
        let mut graph = Graph::new();
        graph.set_straight_line((5.0, 0.0), 2.0);

        assert_eq!(graph.line_anchor(), Some((5.0, 0.0)));
        assert_eq!(graph.line_slope(), Some(2.0));

        match graph.line() {
            GraphDType::Straight { anchor, slope } => {
                assert_eq!(*anchor, (5.0, 0.0));
                assert_eq!(*slope, 2.0);
            }
            _ => panic!("Expected Straight variant"),
        }
    }

    #[wasm_bindgen_test]
    fn test_set_anchor() {
        let mut graph = Graph::new();
        graph.set_straight_line((0.0, 0.0), 1.0);
        graph.set_anchor((3.0, 4.0));

        assert_eq!(graph.line_anchor(), Some((3.0, 4.0)));
        assert_eq!(graph.line_slope(), Some(1.0));
    }

    #[wasm_bindgen_test]
    fn test_set_slope() {
        let mut graph = Graph::new();
        graph.set_straight_line((0.0, 0.0), 1.0);
        graph.set_slope(3.0);

        assert_eq!(graph.line_anchor(), Some((0.0, 0.0)));
        assert_eq!(graph.line_slope(), Some(3.0));
    }

    #[wasm_bindgen_test]
    fn test_pan_straight_line() {
        let mut graph = Graph::new();
        graph.set_straight_line((5.0, 0.0), 1.0);
        let initial_viewport = graph.viewport();
        graph.pan(10.0, 20.0);

        // Pan should work regardless of line mode
        assert!(graph.viewport().xmin < initial_viewport.xmin);
        assert!(graph.viewport().xmax < initial_viewport.xmax);
        assert!(graph.viewport().ymin > initial_viewport.ymin);
        assert!(graph.viewport().ymax > initial_viewport.ymax);
    }

    #[wasm_bindgen_test]
    fn test_pan() {
        let mut graph = Graph::new();
        let initial_viewport = graph.viewport();
        graph.pan(10.0, 20.0);

        // Pan moves viewport opposite to drag
        assert!(graph.viewport().xmin < initial_viewport.xmin);
        assert!(graph.viewport().xmax < initial_viewport.xmax);
        assert!(graph.viewport().ymin > initial_viewport.ymin);
        assert!(graph.viewport().ymax > initial_viewport.ymax);
    }

    #[wasm_bindgen_test]
    fn test_zoom() {
        let mut graph = Graph::new();
        let initial_viewport = graph.viewport();
        graph.zoom(2.0, 400.0, 225.0); // Zoom in 2x at center

        // Zoom in should reduce the viewport range
        let initial_width = initial_viewport.xmax - initial_viewport.xmin;
        let new_width = graph.viewport().xmax - graph.viewport().xmin;
        assert!(new_width < initial_width);

        let initial_height = initial_viewport.ymax - initial_viewport.ymin;
        let new_height = graph.viewport().ymax - graph.viewport().ymin;
        assert!(new_height < initial_height);
    }

    #[wasm_bindgen_test]
    fn test_reset() {
        let mut graph = Graph::new();
        graph.pan(100.0, 100.0);
        graph.zoom(0.5, 400.0, 225.0);
        graph.reset();

        let default = Graph::new();
        assert_eq!(graph.viewport().xmin, default.viewport().xmin);
        assert_eq!(graph.viewport().xmax, default.viewport().xmax);
        assert_eq!(graph.viewport().ymin, default.viewport().ymin);
        assert_eq!(graph.viewport().ymax, default.viewport().ymax);
    }

    #[wasm_bindgen_test]
    fn test_data_at() {
        let mut graph = Graph::new();
        graph.set_points(vec![0.0, 10.0], vec![0.0, 10.0]);

        // Top-left of plot (0, 0) should map to viewport corners
        let (x, y) = graph.data_at(0.0, 0.0);
        assert!((x - 0.0).abs() < 1.0); // Approximately 0
        assert!((y - 10.0).abs() < 1.0); // Approximately 10 (y is inverted)

        // Bottom-right of plot (800, 450) should map to opposite corners
        let (x, y) = graph.data_at(800.0, 450.0);
        assert!((x - 10.0).abs() < 1.0); // Approximately 10
        assert!((y - 0.0).abs() < 1.0); // Approximately 0
    }

    #[wasm_bindgen_test]
    fn test_render_svg() {
        let mut graph = Graph::new();
        graph.set_points(vec![0.0, 1.0, 2.0], vec![0.0, 1.0, 4.0]);

        let svg = graph.render_svg().expect("Failed to render SVG");
        assert!(svg.contains("<svg"));
        assert!(svg.contains("</svg>"));
    }

    #[wasm_bindgen_test]
    fn test_render_svg_straight_line() {
        let mut graph = Graph::new();
        graph.set_straight_line((5.0, 0.0), 2.0);

        let svg = graph.render_svg().expect("Failed to render SVG");
        assert!(svg.contains("<svg"));
        assert!(svg.contains("</svg>"));
    }

    #[wasm_bindgen_test]
    fn test_viewport_data_at() {
        let viewport = Viewport::new(0.0, 10.0, 0.0, 10.0);

        let (x, y) = viewport.data_at(0.0, 0.0, (800, 450));
        assert!((x - 0.0).abs() < 0.01);
        assert!((y - 10.0).abs() < 0.01);

        let (x, y) = viewport.data_at(800.0, 450.0, (800, 450));
        assert!((x - 10.0).abs() < 0.01);
        assert!((y - 0.0).abs() < 0.01);
    }

    #[wasm_bindgen_test]
    fn test_viewport_panned() {
        let viewport = Viewport::new(0.0, 10.0, 0.0, 10.0);

        let panned = viewport.panned(100.0, 100.0, (800, 450));
        assert!(panned.xmin < viewport.xmin);
        assert!(panned.xmax < viewport.xmax);
        assert!(panned.ymin > viewport.ymin);
        assert!(panned.ymax > viewport.ymax);
    }

    #[wasm_bindgen_test]
    fn test_viewport_zoomed() {
        let viewport = Viewport::new(0.0, 10.0, 0.0, 10.0);

        let zoomed = viewport.zoomed(2.0, 400.0, 225.0, (800, 450));
        let initial_width = viewport.xmax - viewport.xmin;
        let new_width = zoomed.xmax - zoomed.xmin;
        assert!(new_width < initial_width);
    }
}
