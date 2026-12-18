use ara1639::{compute, demo_input, grafico_svg, parse_input, Input, PAGINA};
#[test] fn demo_first_value() {
    let r = compute(demo_input()).unwrap();
    assert!((r.identification_confidence - (60.0)).abs() < 0.01, "{}", r.identification_confidence);
}
#[test] fn deterministic() {
    let a = compute(demo_input()).unwrap(); let b = compute(demo_input()).unwrap();
    assert_eq!(a.identification_confidence, b.identification_confidence);
}
#[test] fn invalid_input() {
    assert!(compute(Input { mohs_hardness: 1010.0, specific_gravity: 2.65, luster_score: 6.0, acid_reaction: 0.0 }).is_err());
}
#[test] fn parse_example() {
    let i = parse_input("{\"mohs_hardness\": 7, \"specific_gravity\": 2.65, \"luster_score\": 6, \"acid_reaction\": 0}");
    assert_eq!(i.mohs_hardness, 7.0);
}
#[test] fn grafico_deterministic_and_file() {
    assert_eq!(grafico_svg(), grafico_svg());
    let f = std::fs::read_to_string("assets/grafico.svg").unwrap();
    assert_eq!(f, grafico_svg());
}
#[test] fn trilingual_page() {
    for tok in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "f_mohs_hardness", "r_identification_confidence"] {
        assert!(PAGINA.contains(tok), "missing {}", tok);
    }
    assert_eq!(PAGINA.matches("\"f_mohs_hardness\":").count(), 3);
    assert_eq!(PAGINA.matches("\"r_identification_confidence\":").count(), 3);
}
#[test] fn readmes_and_assets() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let t = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(t.contains(link), "{} missing {}", f, link);
        }
    }
    for f in ["assets/logo.svg", "assets/print.png", "assets/demo.gif", "assets/grafico.svg"] {
        assert!(std::fs::metadata(f).unwrap().len() > 100, "{}", f);
    }
}
