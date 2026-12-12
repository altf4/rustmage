use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};
const RAMPAGE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 2 | 16 | 32,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[Instruction::DestroyThenControllerMaySearchExtraBasicForLand],
    ),
    ..CardRules::EMPTY
};
const PROTECTED: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::INDESTRUCTIBLE,
    ..CardRules::EMPTY
};
#[test]
fn search_cap_uses_actual_land_destruction_and_the_pre_event_controller() {
    let _r = fixture_rules::activate(&[
        (Card::Shock, &RAMPAGE),
        (Card::from_name("Evolving Wilds").unwrap(), &PROTECTED),
    ]);
    let p = Player::P0;
    let other = p.other();
    for (name, destination, maximum) in [
        ("Island", Zone::Exile, 2),
        ("Swiftfoot Boots", Zone::Exile, 1),
        ("Evolving Wilds", Zone::Battlefield, 1),
    ] {
        let mut g = scenario(p);
        put(&mut g, p, "Rest in Peace", Zone::Battlefield);
        let subject = put(&mut g, p, name, Zone::Battlefield);
        g.record_control(g.object_ref(subject), other, None);
        let spell = put(&mut g, p, "Shock", Zone::Hand);
        let basics = [
            put(&mut g, other, "Forest", Zone::Library),
            put(&mut g, other, "Mountain", Zone::Library),
        ];
        cast(&mut g, spell, Some(Target::Card(subject)));
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        assert_eq!(g.state.pending, Pending::OptionalSearch(other));
        assert_eq!(g.object_view(subject).zone, destination);
        let mut declined = g.clone();
        let prior = declined.state.players[other.index()].library.clone();
        act(&mut declined, Action::ChooseOptional { accept: false });
        settle(&mut declined);
        assert_eq!(declined.state.players[other.index()].library, prior);
        act(&mut g, Action::ChooseOptional { accept: true });
        for &basic in basics.iter().take(maximum) {
            act(&mut g, Action::ChooseSearch { card: basic });
        }
        if matches!(g.state.pending, Pending::EffectSearch { .. }) {
            act(&mut g, Action::FinishSearch);
        }
        settle(&mut g);
        for (i, basic) in basics.into_iter().enumerate() {
            assert_eq!(g.on_battlefield(basic), i < maximum);
            if i < maximum {
                assert!(g.object_view(basic).tapped);
                assert_eq!(g.object_view(basic).controller, other);
            }
        }
    }
}
