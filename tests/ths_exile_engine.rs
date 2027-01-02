//! Linked piles, paid loyalty, and simultaneous deployment from a resolution's own exile batch.
use crate::{
    flows::{advance, announce_activation},
    forks::{aim, branch},
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand, Library};
use rustmage_core::{
    cards::{
        authored::{CardRules, one},
        *,
    },
    engine::*,
};

const VAULT: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::ZERO,
            &[Instruction::ExileLibraryTopLinkedFaceDown {
                player: PlayerSet::Each,
                amount: 1,
            }],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::ZERO.with_self_sacrifice(),
            &[
                Instruction::RevealLinkedExile,
                Instruction::ReturnLinkedExileToBattlefield,
            ],
        ),
    ],
    ..CardRules::EMPTY
};

fn activate(g: &mut Game, source: CardId, ability: u16) {
    announce_activation(g, source, ability);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}

#[test]
fn swapping_unknown_library_tops_keeps_both_linked_pile_views_identical() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Mind Stone").unwrap(), &VAULT)]);
    let mut g = scenario(P);
    let vault = put(&mut g, P, "Mind Stone", Battlefield);
    let mut tops = Vec::new();
    for owner in [P, Q] {
        let first = put(&mut g, owner, "Swamp", Library);
        let second = put(&mut g, owner, "Opt", Library);
        tops.push((first, second));
    }
    activate(&mut g, vault, 0);
    let mut alternate = g.clone();
    for owner in [P, Q] {
        let library = &mut alternate.state.players[owner.index()].library;
        let len = library.len();
        library.swap(len - 2, len - 1);
    }
    settle(&mut g);
    settle(&mut alternate);
    for (first, second) in tops {
        assert_eq!(g.object_view(first).zone, Library);
        assert_eq!(g.object_view(second).zone, Exile);
        assert_eq!(alternate.object_view(first).zone, Exile);
        assert_eq!(alternate.object_view(second).zone, Library);
    }
    for viewer in [P, Q] {
        assert_eq!(g.observe(viewer).face_down_exile_links.len(), 2);
        assert_eq!(
            serde_json::to_value(g.observe(viewer)).unwrap(),
            serde_json::to_value(alternate.observe(viewer)).unwrap(),
        );
    }
}

#[test]
fn linked_tops_are_hidden_from_both_players_and_revealed_even_if_they_cannot_enter() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Mind Stone").unwrap(), &VAULT)]);
    let mut g = scenario(P);
    let vault = put(&mut g, P, "Mind Stone", Battlefield);
    let other = put(&mut g, P, "Mind Stone", Battlefield);
    let unrelated = put(&mut g, P, "Island", Library);
    activate(&mut g, other, 0);
    settle(&mut g);
    let land = put(&mut g, P, "Swamp", Library);
    let bear = put(&mut g, Q, "Bear Cub", Library);
    activate(&mut g, vault, 0);
    settle(&mut g);
    let own = put(&mut g, P, "Opt", Library);
    let theirs = put(&mut g, Q, "Divination", Library);
    let original = g.object_ref(vault);
    g.change_controller(original, Q);
    act(&mut g, Action::Pass);
    activate(&mut g, vault, 0);
    settle(&mut g);
    for viewer in [P, Q] {
        let view = g.observe(viewer);
        for owner in [P, Q] {
            assert_eq!(
                view.face_down_exile_links
                    .iter()
                    .filter(|row| row.source == original && row.owner == owner)
                    .count(),
                2
            );
        }
        for id in [land, bear, own, theirs] {
            assert_eq!(g.object_view(id).zone, Exile);
            assert!(!g.can_view_hideaway(viewer, g.object_ref(id)));
        }
    }
    if g.actor() == Some(P) {
        act(&mut g, Action::Pass);
    }
    activate(&mut g, vault, 1);
    assert_eq!(g.object_view(vault).zone, Graveyard);
    g.move_object(vault, Battlefield);
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    settle(&mut g);
    assert_ne!(original, g.object_ref(vault));
    for (id, owner) in [(land, P), (bear, Q)] {
        assert_eq!(g.object_view(id).zone, Battlefield);
        assert_eq!(g.object_view(id).controller, owner);
    }
    for id in [own, theirs] {
        assert_eq!(g.object_view(id).zone, Exile);
        assert!(!g.exiled_face_down(g.object_ref(id)));
    }
    assert!(g.exiled_face_down(g.object_ref(unrelated)));
    assert_eq!(g.observe(P).face_down_exile_links.len(), 2);
}

#[test]
fn empty_libraries_and_stale_incarnations_do_not_provide_linked_cards() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Mind Stone").unwrap(), &VAULT)]);
    let mut g = scenario(P);
    let vault = put(&mut g, P, "Mind Stone", Battlefield);
    for id in g.state.players[1].library.clone() {
        g.move_object(id, Exile);
    }
    let old = put(&mut g, P, "Bear Cub", Library);
    activate(&mut g, vault, 0);
    g.move_object(vault, Hand);
    g.move_object(vault, Battlefield);
    settle(&mut g);
    assert_eq!(g.observe(P).face_down_exile_links.len(), 1);
    let stale = put(&mut g, P, "Plains", Library);
    activate(&mut g, vault, 0);
    settle(&mut g);
    g.move_object(stale, Graveyard);
    g.move_object(stale, Exile);
    activate(&mut g, vault, 1);
    settle(&mut g);
    assert_eq!(g.object_view(old).zone, Exile);
    assert!(g.exiled_face_down(g.object_ref(old)));
    assert_eq!(g.object_view(stale).zone, Exile);
    assert!(!g.exiled_face_down(g.object_ref(stale)));
}

#[test]
fn a_revealed_aura_without_a_legal_attachment_remains_face_up() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Mind Stone").unwrap(), &VAULT)]);
    let mut g = scenario(P);
    let vault = put(&mut g, P, "Mind Stone", Battlefield);
    let aura = put(&mut g, Q, "Pacifism", Library);
    activate(&mut g, vault, 0);
    settle(&mut g);
    let first = g.object_ref(aura);
    assert!(g.exiled_face_down(first));
    activate(&mut g, vault, 1);
    settle(&mut g);
    assert_eq!(g.object_view(aura).zone, Exile);
    assert_eq!(first, g.object_ref(aura));
    assert!(!g.exiled_face_down(first));
    for viewer in [P, Q] {
        assert!(g.observe(viewer).face_down_exile_links.is_empty());
    }
}

const WALKER: &str = "Ajani, Caller of the Pride";
const LINK: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::ZERO,
            one(TargetRule::OPPONENT),
            &[Instruction::ExileTargetLibraryLinked(3)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::ZERO,
            &[Instruction::ExileOpposingHandAndGraveyardLinked],
        ),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::Loyalty,
                },
                Instruction::ReturnLinkedCreatureAtLoyaltyX(&["Nightmare"]),
            ],
        ),
    ],
    ..CardRules::EMPTY
};

#[test]
fn paid_loyalty_selects_from_both_links_after_the_source_leaves_and_keeps_the_extra_type() {
    let _rules = fixture_rules::activate(&[(Card::from_name(WALKER).unwrap(), &LINK)]);
    let mut g = scenario(P);
    let source = put(&mut g, P, WALKER, Battlefield);
    g.add_counter(source, CounterKind::Loyalty, 2);
    let top = put(&mut g, Q, "Bear Cub", Library);
    let wrong = put(&mut g, Q, "Hill Giant", Library);
    let gear = put(&mut g, Q, "Mind Stone", Library);
    let hand = put(&mut g, Q, "Grizzly Bears", Hand);
    let dead = put(&mut g, Q, "Runeclaw Bear", Graveyard);
    let own = put(&mut g, P, "Bear Cub", Hand);
    let own_grave = put(&mut g, P, "Bear Cub", Graveyard);
    announce_activation(&mut g, source, 0);
    aim(&mut g, Target::Player(Q));
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    settle(&mut g);
    activate(&mut g, source, 1);
    assert_eq!(g.object_view(hand).zone, Hand);
    settle(&mut g);
    for id in [top, wrong, gear, hand, dead] {
        assert_eq!(g.object_view(id).zone, Exile);
    }
    assert_eq!(g.object_view(own).zone, Hand);
    assert_eq!(g.object_view(own_grave).zone, Graveyard);
    g.move_object(dead, Graveyard);
    g.move_object(dead, Exile);
    announce_activation(&mut g, source, 2);
    reject(&mut g, Action::ChooseSourceCounterAmount { amount: 3 });
    branch(&mut g, Action::ChooseSourceCounterAmount { amount: 2 });
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    assert_eq!(g.object_view(source).zone, Graveyard);
    passes(&mut g);
    assert_eq!(g.actor(), Some(P));
    reject(&mut g, Action::ChooseOptional { accept: false });
    for id in [wrong, gear, dead] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseLinkedExile { object });
    }
    for id in [hand, top] {
        let mut other = g.clone();
        let object = other.object_ref(id);
        branch(&mut other, Action::ChooseLinkedExile { object });
        settle(&mut other);
        assert_eq!(other.object_view(id).zone, Battlefield);
        assert_eq!(other.object_view(id).controller, P);
        advance(&mut other, |game| game.state.pending == Pending::Attackers);
        branch(&mut other, Action::FinishAttackers);
        advance(&mut other, |game| {
            game.state.active == Q && game.state.step == Step::Main1
        });
        assert!(other.has_subtype(id, "Bear"));
        assert!(other.has_subtype(id, "Nightmare"));
        other.move_object(id, Hand);
        other.move_object(id, Battlefield);
        assert!(!other.has_subtype(id, "Nightmare"));
    }
}

#[test]
fn zero_loyalty_payment_compares_against_zero_and_has_no_prompt_without_a_match() {
    let _rules = fixture_rules::activate(&[(Card::from_name(WALKER).unwrap(), &LINK)]);
    for name in ["Forest", "Ornithopter"] {
        let mut g = scenario(P);
        let source = put(&mut g, P, WALKER, Battlefield);
        g.add_counter(source, CounterKind::Loyalty, 3);
        let card = put(&mut g, Q, name, Graveyard);
        activate(&mut g, source, 1);
        settle(&mut g);
        announce_activation(&mut g, source, 2);
        act(&mut g, Action::ChooseSourceCounterAmount { amount: 0 });
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(&mut g);
        }
        passes(&mut g);
        if name == "Ornithopter" {
            let object = g.object_ref(card);
            branch(&mut g, Action::ChooseLinkedExile { object });
            assert!(g.has_subtype(card, "Nightmare"));
        } else {
            assert_eq!(g.object_view(card).zone, Exile);
        }
        settle(&mut g);
        assert_eq!(g.counter_count(source, CounterKind::Loyalty), 3);
    }
}

#[test]
fn a_copied_loyalty_ability_keeps_paid_x_and_rechecks_survivors_after_tribute() {
    let _rules = fixture_rules::activate(&[(Card::from_name(WALKER).unwrap(), &LINK)]);
    let mut g = scenario(P);
    let source = put(&mut g, P, WALKER, Battlefield);
    g.add_counter(source, CounterKind::Loyalty, 6);
    let camera = put(&mut g, P, "Peter Parker's Camera", Battlefield);
    g.add_counter(camera, CounterKind::Film, 1);
    let giant = put(&mut g, Q, "Pharagax Giant", Hand);
    let beast = put(&mut g, Q, "Nessian Demolok", Graveyard);
    let bear = put(&mut g, Q, "Bear Cub", Graveyard);
    activate(&mut g, source, 1);
    settle(&mut g);
    announce_activation(&mut g, source, 2);
    act(&mut g, Action::ChooseSourceCounterAmount { amount: 5 });
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    let original = g.state.stack.last().unwrap().id;
    act(
        &mut g,
        Action::AnnounceActivate {
            card: camera,
            ability: 0,
            counter_payment: Counters::of(CounterKind::Film, 1),
        },
    );
    aim(&mut g, Target::Stack(original));
    pay(&mut g);
    passes(&mut g);
    if g.legal_actions().contains(&Action::FinishStackTargets) {
        branch(&mut g, Action::FinishStackTargets);
    }
    assert!(g.state.stack.last().unwrap().is_copy);
    assert_eq!(g.state.stack.last().unwrap().loyalty_x, Some(5));
    let first = g.object_ref(giant);
    let invalid = g.object_ref(bear);
    for (id, amount) in [(giant, 2), (beast, 3)] {
        passes(&mut g);
        reject(&mut g, Action::ChooseLinkedExile { object: invalid });
        if id == beast {
            reject(&mut g, Action::ChooseLinkedExile { object: first });
        }
        let object = g.object_ref(id);
        branch(&mut g, Action::ChooseLinkedExile { object });
        assert_eq!(g.actor(), Some(Q));
        assert_eq!(g.observe(Q).entry_tribute.unwrap().entrant, Some(object));
        branch(&mut g, Action::ChooseEntryTribute { pay: true });
        assert_eq!(g.object_view(id).controller, P);
        assert!(g.has_subtype(id, "Nightmare"));
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), amount);
    }
    settle(&mut g);
    assert_eq!(g.counter_count(source, CounterKind::Loyalty), 1);
}

const BATCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(4),
                result: LibraryExile::Remember,
            },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::DeployAnyRememberedExiles {
                    kinds: CREATURE_KIND | LAND_KIND,
                },
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(0),
                optional_skip: None,
            },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn a_selected_exile_subset_enters_together_without_spending_the_land_play() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &BATCH)]);
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Shock", Hand);
    let unrelated = put(&mut g, P, "Bear Cub", Exile);
    let hand_land = put(&mut g, P, "Island", Hand);
    let [land, bear, artifact, observer] = ["Mountain", "Bear Cub", "Mind Stone", "Soul Warden"]
        .map(|name| put(&mut g, P, name, Library));
    cast(&mut g, spell, None);
    passes(&mut g);
    let pick = |id| Action::ChooseEffectObject {
        object: g.object_ref(id),
    };
    for id in [unrelated, artifact] {
        let action = pick(id);
        reject(&mut g.clone(), action);
    }
    for mask in 0..8 {
        let mut game = g.clone();
        for (bit, id) in [land, bear, observer].into_iter().enumerate() {
            if mask & (1 << bit) != 0 {
                branch(&mut game, pick(id));
                if game.state.resolving.is_some() {
                    reject(&mut game, pick(id));
                    assert_eq!(game.object_view(id).zone, Exile);
                }
            }
        }
        if mask != 7 {
            branch(&mut game, Action::FinishEffectChoice);
        }
        settle(&mut game);
        for (bit, id) in [land, bear, observer].into_iter().enumerate() {
            let expected = if mask & (1 << bit) != 0 {
                Battlefield
            } else {
                Exile
            };
            assert_eq!(game.object_view(id).zone, expected);
        }
        assert_eq!(game.object_view(artifact).zone, Exile);
        assert_eq!(game.object_view(unrelated).zone, Exile);
        assert_eq!(
            game.state.players[0].life,
            if mask & 6 == 6 { 21 } else { 20 }
        );
        branch(&mut game, Action::PlayLand { card: hand_land });
        assert_eq!(game.object_view(hand_land).zone, Battlefield);
    }
}

#[test]
fn an_empty_or_ineligible_exile_batch_offers_no_choice() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &BATCH)]);
    for count in 0..=3 {
        let mut g = scenario(P);
        for id in g.state.players[0].library.clone() {
            g.move_object(id, Exile);
        }
        for _ in 0..count {
            put(&mut g, P, "Divination", Library);
        }
        let spell = put(&mut g, P, "Shock", Hand);
        cast(&mut g, spell, None);
        settle(&mut g);
        assert!(g.state.players[0].library.is_empty());
        assert!(g.state.resolving.is_none());
    }
}

#[test]
fn simultaneous_selected_cards_wait_for_the_opponents_entry_replacement() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &BATCH)]);
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Shock", Hand);
    let [land, giant, other, _] = ["Swamp", "Pharagax Giant", "Grizzly Bears", "Opt"]
        .map(|name| put(&mut g, P, name, Library));
    cast(&mut g, spell, None);
    passes(&mut g);
    for id in [giant, land] {
        let object = g.object_ref(id);
        branch(&mut g, Action::ChooseEffectObject { object });
    }
    branch(&mut g, Action::FinishEffectChoice);
    assert_eq!(g.actor(), Some(Q));
    assert_eq!(
        g.observe(Q).entry_tribute.unwrap().entrant,
        Some(g.object_ref(giant))
    );
    for id in [giant, land, other] {
        assert_eq!(g.object_view(id).zone, Exile);
    }
    for pay in [false, true] {
        let mut trial = g.clone();
        branch(&mut trial, Action::ChooseEntryTribute { pay });
        settle(&mut trial);
        for id in [giant, land] {
            assert_eq!(trial.object_view(id).zone, Battlefield);
        }
        assert_eq!(trial.object_view(other).zone, Exile);
        assert_eq!(
            trial.counter_count(giant, CounterKind::PlusOne),
            if pay { 2 } else { 0 }
        );
        assert_eq!(trial.state.players[1].life, if pay { 20 } else { 15 });
    }
}
