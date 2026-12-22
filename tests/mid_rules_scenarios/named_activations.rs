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
fn naming_effects_include_star_trek_cards() {
    let p = Player::P0;
    for (source, control, addition) in [
        ("Pithing Needle", "Llanowar Elves", "Tal Shiar Analyst"),
        ("Silverquill Silencer", "Bear Cub", "The Holodeck"),
        ("Petrified Hamlet", "Forest", "Artificial Anomaly"),
    ] {
        let mut g = scenario(p);
        let target = if source == "Silverquill Silencer" {
            put(&mut g, p.other(), "High Fae Trickster", Zone::Battlefield);
            put(&mut g, p.other(), addition, Zone::Hand)
        } else {
            put(&mut g, p.other(), addition, Zone::Battlefield)
        };
        let card = put(&mut g, p, source, Zone::Hand);
        if source == "Petrified Hamlet" {
            act(&mut g, Action::PlayLand { card });
        } else {
            cast(&mut g, card, None);
        }
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        let actions = g.legal_actions();
        let named = |wanted: &str| {
            actions.iter().find(|a| {
                matches!(a,
                Action::ChooseEntryValue { value: EntryChoiceValue::CardName(n) }
                    if n.as_str() == wanted)
            })
        };
        let mut other_name = g.clone();
        act(&mut other_name, named(control).unwrap().clone());
        act(&mut other_name, Action::Pass);
        if source == "Silverquill Silencer" {
            assert!(named("Artificial Anomaly").is_none());
        }
        if source == "Petrified Hamlet" {
            assert!(named("The Holodeck").is_none());
        }
        let action = named(addition).unwrap_or_else(|| panic!("{source} cannot name {addition}"));
        act(&mut g, action.clone());
        assert_eq!(
            g.object_view(card).entry_choice,
            Some(EntryChoiceValue::CardName(
                CardName::from_name(addition).unwrap()
            ))
        );
        act(&mut g, Action::Pass);
        if source == "Silverquill Silencer" {
            for (branch, hit) in [(&mut g, true), (&mut other_name, false)] {
                cast(branch, target, None);
                settle(branch);
                assert_eq!(
                    branch.state.players[p.other().index()].life,
                    if hit { 17 } else { 20 }
                );
                assert_eq!(
                    branch.state.players[p.index()].cards_drawn_this_turn,
                    u64::from(hit)
                );
            }
        } else {
            let activate = Action::AnnounceActivate {
                card: target,
                ability: u16::from(source == "Petrified Hamlet"),
                counter_payment: Counters::default(),
            };
            assert!(other_name.legal_actions().contains(&activate));
            reject(&mut g, activate);
            if source == "Petrified Hamlet" {
                act(
                    &mut g,
                    Action::ActivateMana {
                        card: target,
                        ability: 0,
                        payment: [0; 6],
                        counter_payment: Counters::default(),
                        production: [0, 0, 0, 0, 0, 1],
                    },
                );
            }
        }
    }
}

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
