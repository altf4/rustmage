use super::*;
const COLORLESS: Mana = [0, 0, 0, 0, 0, 1];

#[test]
fn mana_requires_the_source_and_a_distinct_eligible_tap_before_spell_payment() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Moonsnare Prototype", Zone::Battlefield);
    let rival = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Gingerbrute", Zone::Hand);
    g.state.players[p.index()].mana = [0; 6];
    let start = Action::AnnounceCast { card: spell };
    let mana = Action::AnnounceMana {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
        production: COLORLESS,
    };
    reject(&mut g, mana.clone());
    reject(&mut g, start.clone());
    let own = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.state.objects[own as usize].summoning_sick = true;
    reject(&mut g, start.clone());
    let saved = g.snapshot();
    let idx = g.legal_actions().iter().position(|a| *a == mana).unwrap();
    let mut branch = g.clone();
    branch.apply_index(p, g.revision(), idx).unwrap();
    act(&mut g, mana);
    assert_eq!(g.snapshot(), branch.snapshot());
    for card in [source, rival] {
        let object = g.object_ref(card);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    let object = g.object_ref(own);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    assert!(g.object_view(own).tapped && g.object_view(source).tapped);
    act(&mut g, start);
    pay(&mut g);
    settle(&mut g);
    assert!(g.on_battlefield(spell));
    branch.restore(&saved).unwrap();
    assert!(!branch.object_view(own).tapped && !branch.object_view(source).tapped);
}
