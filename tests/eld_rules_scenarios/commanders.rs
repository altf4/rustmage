//! The card designation belongs to its owner, across copies and zone changes.
use crate::{eld::branch, support::*};
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const P: Player = Player::P0;
const OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OwnedCommanderEntersOrAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
const SOURCE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::CommanderIdentity)],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}
fn tap(card: CardId, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production,
    }
}
fn decks(card: Card) -> Config {
    Config {
        decks: [
            vec![
                card,
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::Forest,
            ],
            vec![Card::Island; 7],
        ],
        seed: 23,
        starting_player: P,
        deck_rules: DeckRules::Freeform,
    }
}
fn ready(card: Card) -> Game {
    let mut g = Game::new_with_commanders(decks(card), [Some(card), None]).unwrap();
    for seat in [P, P.other()] {
        g.apply(seat, Action::Keep).unwrap();
    }
    for _ in 0..8 {
        if g.state.step == Step::Main1 && g.state.pending == Pending::Priority {
            return g;
        }
        let action = if matches!(g.state.pending, Pending::OpeningHand { .. }) {
            Action::FinishOpeningHand
        } else {
            Action::Pass
        };
        act(&mut g, action);
    }
    panic!("did not reach precombat main phase")
}
#[test]
fn designation_is_unique_and_public_but_the_shuffled_position_is_private() {
    let card = named("Glissa Sunslayer");
    let mut config = decks(card);
    let designation = [Some(card), None];
    let outside = OutsideGameConfig {
        mode: OutsideGameMode::CasualCollection,
        pools: [vec![card], vec![card]],
    };
    let combined =
        Game::new_with_outside_and_commanders(config.clone(), outside.clone(), designation, false)
            .unwrap();
    assert_eq!(combined.commander(P), Some(card));
    assert_eq!(combined.commander(P.other()), None);
    assert!(
        Game::new_with_outside_and_commanders(config.clone(), outside, [None, Some(card)], false)
            .is_err()
    );
    let first = Game::new_with_commanders(config.clone(), designation).unwrap();
    config.decks[0].swap(0, 2);
    let other = Game::new_with_commanders(config.clone(), designation).unwrap();
    assert_eq!(first.observe(P.other()).players[0].commander, Some(card));
    assert_eq!(
        serde_json::to_vec(&first.observe(P.other())).unwrap(),
        serde_json::to_vec(&other.observe(P.other())).unwrap()
    );
    assert!(
        first
            .observe(P)
            .objects
            .iter()
            .any(|view| view.commander && view.card == card)
    );
    assert!(
        !first
            .observe(P.other())
            .objects
            .iter()
            .any(|view| view.commander)
    );
    assert!(Game::new_with_commanders(config.clone(), [None, Some(card)]).is_err());
    config.decks[0][3] = card;
    assert!(Game::new_with_commanders(config, designation).is_err());
    assert!(
        Game::new_with_commanders(decks(Card::GrizzlyBears), [Some(Card::GrizzlyBears), None])
            .is_err()
    );
}

#[test]
fn mana_uses_starting_identity_and_current_controller_including_no_colors() {
    let lantern = named("Soul-Guide Lantern");
    let _scope = fixture_rules::activate(&[(lantern, &SOURCE)]);
    for (name, identity) in [
        ("Glissa Sunslayer", 20),
        ("Tazri, Beacon of Unity", 31),
        ("Esika, God of the Tree", 31),
        ("Karn, Living Legacy", 0),
    ] {
        let card = named(name);
        assert_eq!(card.color_identity(), identity);
        let mut g = ready(card);
        let source = spawn(&mut g, P, lantern, Zone::Battlefield);
        let other = spawn(&mut g, P.other(), lantern, Zone::Battlefield);
        let commander = g.state.players[0].commander.unwrap().0;
        g.move_object(commander, Zone::Exile);
        for i in 0..6 {
            let mut child = g.clone();
            let mut mana = [0; 6];
            mana[i] = 1;
            if identity & (1 << i) == 0 {
                reject(&mut child, tap(source, mana));
            } else {
                branch(&mut child, tap(source, mana));
                assert_eq!(child.state.players[0].mana, mana);
            }
        }
        if identity == 0 {
            branch(&mut g, tap(source, [0; 6]));
            assert_eq!(g.state.players[0].mana, [0; 6]);
            assert!(g.object_view(source).tapped);
        } else {
            reject(&mut g, tap(source, [0; 6]));
        }
        act(&mut g, Action::Pass);
        branch(&mut g, tap(other, [0; 6]));
        assert_eq!(g.state.players[1].mana, [0; 6]);
    }
}
#[test]
fn copied_names_do_not_count_but_the_owned_card_counts_under_opposing_control() {
    let lantern = named("Soul-Guide Lantern");
    let commander = named("Glissa Sunslayer");
    let _scope = fixture_rules::activate(&[(lantern, &OBSERVER)]);
    let mut g = ready(commander);
    spawn(&mut g, P, lantern, Zone::Battlefield);
    spawn(&mut g, P.other(), lantern, Zone::Battlefield);
    let physical = g.state.players[0].commander.unwrap().0;
    let another = spawn(&mut g, P, commander, Zone::Hand);
    g.move_object(another, Zone::Battlefield);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    assert!(!g.object_view(another).commander);
    g.move_object(another, Zone::Graveyard);
    let mut movement = g.entry_move(physical, Zone::Battlefield, false);
    movement.controller = P.other();
    g.stage_entries(vec![movement], None);
    g.prepare_triggers();
    assert!(g.object_view(physical).commander);
    assert_eq!(g.object_view(physical).controller, P.other());
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 21);
    assert_eq!(g.state.players[1].life, 20);
    g.state.active = P.other();
    g.state.priority = P.other();
    g.state.pending = Pending::Attackers;
    g.state.step = Step::Attackers;
    g.state.objects[physical as usize].summoning_sick = false;
    act(&mut g, Action::Attack { card: physical });
    branch(&mut g, Action::FinishAttackers);
    g.move_object(physical, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 22);
    assert_eq!(g.state.players[1].life, 20);
    g.move_object(physical, Zone::Battlefield);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 23);
}
