use crate::support::*;
use rustmage as _;
use rustmage_core::{CardName, cards::authored::*, cards::*, engine::*};

const NAME_LOCK: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CardName),
        named_activation_lock: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn naming_a_land_without_looking_at_a_hand_locks_channel_but_preserves_its_mana() {
    let source = Card::from_name("Sorcerous Spyglass").unwrap();
    let _r = fixture_rules::activate(&[(source, &NAME_LOCK)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let lock = spawn(&mut g, p, source, Zone::Hand);
    let name = "Boseiju, Who Endures";
    let land = put(&mut g, p, name, Zone::Battlefield);
    let hidden = put(&mut g, p, name, Zone::Hand);
    put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
    put(&mut g, p.other(), "Shock", Zone::Hand);
    let channel = Action::AnnounceActivate {
        card: hidden,
        ability: 1,
        counter_payment: Counters::default(),
    };
    assert!(g.legal_actions().contains(&channel));
    cast(&mut g, lock, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    for viewer in [p, p.other()] {
        assert!(
            g.observe(viewer)
                .entry_value
                .unwrap()
                .opponent_hand
                .is_none()
        );
    }
    let before = g.snapshot();
    act(
        &mut g,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CardName(CardName::from_name(name).unwrap()),
        },
    );
    assert!(!g.legal_actions().contains(&channel));
    reject(&mut g, channel.clone());
    let mana = Action::ActivateMana {
        card: land,
        ability: 0,
        counter_payment: Counters::default(),
        production: [0, 0, 0, 0, 1, 0],
        payment: [0; 6],
    };
    assert!(g.legal_actions().contains(&mana));
    let mut left = g.clone();
    left.move_object(lock, Zone::Hand);
    assert!(left.legal_actions().contains(&channel));
    g.restore(&before).unwrap();
    act(
        &mut g,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CardName(CardName::from_name("Forest").unwrap()),
        },
    );
    act(&mut g, channel);
}
