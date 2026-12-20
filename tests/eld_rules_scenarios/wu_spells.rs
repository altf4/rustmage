//! A spell remains distinct from the physical card and any copies it produces.
use crate::eld::branch;
use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const COUNTER_MILL: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[
            Instruction::Counter,
            Instruction::Mill(PlayerSet::TargetController, MillAmount::Fixed(3)),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn counter_then_mill_remembers_the_spell_controller_even_if_countering_fails() {
    let _guard = fixture_rules::activate(&[(Card::Shock, &COUNTER_MILL)]);
    let p = Player::P1;
    for (name, zone) in [
        ("Grizzly Bears", Zone::Graveyard),
        ("Hullbreaker Horror", Zone::Battlefield),
    ] {
        let mut g = scenario(p);
        let original = put(&mut g, p, name, Zone::Hand);
        let counter = put(&mut g, p.other(), "Shock", Zone::Hand);
        cast(&mut g, original, None);
        act(&mut g, Action::Pass);
        cast(&mut g, counter, Some(Target::Spell(original)));
        act(&mut g, Action::Pass);
        branch(&mut g, Action::Pass);
        settle(&mut g);
        assert_eq!(g.object_view(original).zone, zone);
        assert_eq!(g.state.players[p.index()].library.len(), 5);
        assert_eq!(g.state.players[p.other().index()].library.len(), 8);
    }
}

#[test]
fn countering_a_copy_mills_its_controller_and_leaves_the_original_spell() {
    let _guard = fixture_rules::activate(&[(Card::Shock, &COUNTER_MILL)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let original = put(&mut g, p, "Bear Cub", Zone::Hand);
    let copy = put(&mut g, p, "Double Major", Zone::Hand);
    let counter = put(&mut g, p.other(), "Shock", Zone::Hand);
    cast(&mut g, original, None);
    cast(&mut g, copy, Some(Target::Spell(original)));
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let top = g.state.stack.last().unwrap();
    assert!(top.is_copy);
    let id = top.id;
    act(&mut g, Action::Pass);
    cast(&mut g, counter, Some(Target::Stack(id)));
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.object_view(original).zone, Zone::Stack);
    assert_eq!(g.state.players[p.index()].library.len(), 5);
    assert_eq!(g.state.players[p.other().index()].library.len(), 8);
    settle(&mut g);
    assert!(g.on_battlefield(original));
}

const COPY: Instruction = Instruction::CopyCapturedSpell {
    count: SpellCopyCount::One,
    retarget: true,
};
const HAND_ONLY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLife(PlayerSet::Controller, 1)],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CastFromHand(&TriggerCondition::SelfCast),
        targets: TargetPlan::NONE,
        program: &[COPY, COPY],
    }],
    ..CardRules::EMPTY
};

#[test]
fn own_cast_checks_its_origin_before_queueing_a_copy_trigger() {
    let _guard = fixture_rules::activate(&[(Card::Shock, &HAND_ONLY)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, None);
    assert_eq!(g.state.stack.len(), 2);
    let mut countered = g.clone();
    assert!(countered.counter_stack_item(countered.state.stack[0].id, false));
    settle(&mut countered);
    assert_eq!(countered.state.players[p.index()].life, 22);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 23);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    g.grant_graveyard_permission(p, g.object_ref(spell), GraveyardCastKind::Cast);
    cast(&mut g, spell, None);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 24);
}

const WISH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseOutsideNoncreatureCard],
    ),
    ..CardRules::EMPTY
};

fn wish(pool: Vec<Card>) -> Game {
    let p = Player::P0;
    let configured = Game::new_with_outside(
        Config {
            decks: [vec![Card::Forest; 7], vec![Card::Forest; 7]],
            seed: 731,
            starting_player: p,
            deck_rules: DeckRules::Freeform,
        },
        OutsideGameConfig {
            mode: OutsideGameMode::CasualCollection,
            pools: [pool, vec![Card::Island]],
        },
    )
    .unwrap();
    let mut g = scenario(p);
    g.state.outside_game = configured.state.outside_game;
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    g
}

#[test]
fn only_the_selected_noncreature_is_revealed_and_a_missing_pick_is_private() {
    let _guard = fixture_rules::activate(&[(Card::Shock, &WISH)]);
    let p = Player::P0;
    let creature = Card::from_name("Bear Cub").unwrap();
    let instant = Card::from_name("Opt").unwrap();
    let mut g = wish(vec![creature, Card::Forest, instant]);
    let mut missing = wish(vec![creature; 3]);
    assert_eq!(
        serde_json::to_value(g.observe(p.other())).unwrap(),
        serde_json::to_value(missing.observe(p.other())).unwrap()
    );
    assert!(g.observe(p.other()).outside_choice.unwrap().pool.is_none());
    reject(&mut g, Action::ChooseOutsideCard { index: 0 });
    assert_eq!(
        missing.legal_actions(),
        [Action::Concede, Action::DeclineOutsideCards]
    );
    branch(&mut missing, Action::DeclineOutsideCards);
    assert_eq!(missing.hand_count(p), 0);
    for (index, expected) in [(1, Card::Forest), (2, instant)] {
        let mut child = g.clone();
        branch(&mut child, Action::ChooseOutsideCard { index });
        settle(&mut child);
        let public = child.observe(p.other());
        assert_eq!(public.known_hand.len(), 1);
        let picked = child.object_view(public.known_hand[0].card);
        assert_eq!(
            (picked.card, picked.owner, picked.zone),
            (expected, p, Zone::Hand)
        );
        assert_eq!(
            child.observe(p).owned_outside.unwrap()[p.index()]
                .as_ref()
                .unwrap()
                .len(),
            2
        );
    }
    assert_eq!(g.hand_count(p), 0);
}

#[test]
fn simultaneous_destruction_spares_native_and_all_type_giants() {
    const SWEEP: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::DestroyCreaturesWithoutSubtype("Giant")],
        ),
        ..CardRules::EMPTY
    };
    let _guard = fixture_rules::activate(&[(Card::Shock, &SWEEP)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let giant = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let changeling = put(&mut g, p.other(), "Masked Vandal", Zone::Battlefield);
    let land = put(&mut g, p.other(), "Mountain", Zone::Battlefield);
    let bears =
        [p, p.other()].map(|player| put(&mut g, player, "Grizzly Bears", Zone::Battlefield));
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    for id in [land, giant, changeling] {
        assert!(g.on_battlefield(id));
    }
    for id in bears {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
}
