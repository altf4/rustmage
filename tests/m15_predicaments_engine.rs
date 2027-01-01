//! An unrevealed mana-value guess and the exact, private child-cast offer.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

#[path = "m15_support/predicaments.rs"]
mod guesses;

fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn combat(g: &mut Game, attacker: CardId) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(g, Action::Attack { card: attacker });
    act(g, Action::FinishAttackers);
    pass_pair(g);
    act(g, Action::FinishBlockers);
    pass_pair(g);
    assert_eq!(g.state.step, Step::CombatDamage);
    assert_eq!(g.state.stack.len(), 1);
    // Neither the choice nor the subsequent permission needs the source to remain.
    g.move_object(attacker, Zone::Exile);
    pass_pair(g);
}

fn select(chosen: ObjectRef) -> Action {
    Action::ChooseHandCard {
        object: Some(chosen),
    }
}

fn free(object: ObjectRef, face: CastFace) -> Action {
    Action::CastFreeDuringResolution { object, face }
}

fn owned(g: &mut Game, action: Action) {
    let index = g.legal_actions().iter().position(|a| a == &action).unwrap();
    let before = g.snapshot();
    let mut branch = g.clone();
    branch
        .apply_index(g.actor().unwrap(), g.revision(), index)
        .unwrap();
    act(g, action);
    assert_eq!(branch.snapshot(), g.snapshot());
    branch.restore(&before).unwrap();
    assert_eq!(branch.snapshot(), before);
}

#[test]
fn correct_declined_and_impossible_casts_have_identical_guesser_observations() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &guesses::WATCH)]);
    for p in [Player::P0, Player::P1] {
        let q = p.other();
        let mut g = scenario(p);
        let attacker = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
        let foreign = put(&mut g, q, "Hill Giant", Zone::Hand);
        let cards = ["Hill Giant", "Serra Angel", "Forest", "Cancel"]
            .map(|name| put(&mut g, p, name, Zone::Hand))
            .map(|id| g.object_ref(id));
        // Even if some identities were already known, the guesser cannot
        // distinguish which card was set apart.
        g.remember_public_hand(cards[0]);
        combat(&mut g, attacker);
        assert_eq!(g.state.pending, Pending::HandCardChoice { player: p });
        assert_eq!(g.observe(p).hand_choice.unwrap().candidates, cards);
        assert!(g.observe(q).hand_choice.is_none());
        let other = g.object_ref(foreign);
        reject(&mut g, select(other));
        reject(&mut g, Action::ChooseHandCard { object: None });
        let public = |g: &Game| serde_json::to_value(g.observe(q)).unwrap();
        let mut trace = None;
        for chosen in cards {
            let mut branch = g.clone();
            owned(&mut branch, select(chosen));
            assert_eq!(branch.actor(), Some(q));
            let question = branch.observe(q).mana_value_guess.unwrap();
            assert_eq!(question.player, q);
            assert_eq!(
                (
                    question.greater_than,
                    question.chosen,
                    question.guessed_greater
                ),
                (4, None, None)
            );
            assert_eq!(
                branch.observe(p).mana_value_guess.unwrap().chosen,
                Some(chosen)
            );
            let before = public(&branch);
            owned(&mut branch, Action::ChooseOptional { accept: true });
            assert_eq!(branch.actor(), Some(p));
            assert!(branch.observe(q).resolution_free_casts.is_none());
            assert_eq!(branch.observe(q).mana_value_guess.unwrap().chosen, None);
            let answer = branch.observe(p).mana_value_guess.unwrap();
            assert_eq!(
                (answer.chosen, answer.guessed_greater),
                (Some(chosen), Some(true))
            );
            for object in cards {
                let action = free(object, CastFace::Normal);
                if object == cards[0] && chosen == object {
                    assert!(branch.legal_actions().contains(&action));
                } else {
                    reject(&mut branch, action);
                }
            }
            reject(
                &mut branch,
                Action::PlayLand {
                    card: cards[2].card,
                },
            );
            let offered = public(&branch);
            owned(&mut branch, Action::FinishResolutionCasts);
            assert_eq!(branch.state.pending, Pending::Priority);
            assert!(branch.observe(p).mana_value_guess.is_none());
            assert_eq!(branch.object_ref(chosen.card), chosen);
            assert_eq!(branch.object_view(chosen.card).zone, Zone::Hand);
            let observed = [before, offered, public(&branch)];
            assert_eq!(&observed, trace.get_or_insert_with(|| observed.clone()));
        }
    }
}

#[test]
fn a_split_cards_combined_value_controls_the_guess_and_both_halves_are_free() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &guesses::WATCH)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let attacker = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let split = put(&mut g, p, "Thrash // Threat", Zone::Hand);
    let chosen = g.object_ref(split);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    combat(&mut g, attacker);
    owned(&mut g, select(chosen));
    let mut correct = g.clone();
    act(&mut correct, Action::ChooseOptional { accept: true });
    owned(&mut g, Action::ChooseOptional { accept: false });
    for face in [CastFace::SplitLeft, CastFace::SplitRight] {
        reject(&mut correct, free(chosen, face));
        assert!(g.legal_actions().contains(&free(chosen, face)));
    }
    reject(&mut g, free(chosen, CastFace::Normal));
    owned(&mut g, free(chosen, CastFace::SplitRight));
    pay(&mut g);
    let cast = g.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(cast.payment, [0; 6]);
    assert_eq!(cast.face, CastFace::SplitRight);
    assert_eq!(cast.method, CastMethod::Free);
    act(&mut g, Action::FinishResolutionCasts);
    settle(&mut g);
    assert_eq!(g.object_view(split).zone, Zone::Graveyard);
    assert_eq!(g.controlled_token_ids(p).count(), 1);
}

#[test]
fn free_cast_keeps_x_zero_and_disallows_bestow_and_unpayable_additional_costs() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &guesses::WATCH)]);
    let p = Player::P1;
    for name in ["Nyxborn Hydra", "Tormenting Voice"] {
        let mut g = scenario(p);
        let attacker = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
        put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let spell = put(&mut g, p, name, Zone::Hand);
        let chosen = g.object_ref(spell);
        combat(&mut g, attacker);
        act(&mut g, select(chosen));
        act(&mut g, Action::ChooseOptional { accept: true });
        let cast = free(chosen, CastFace::Normal);
        if name == "Tormenting Voice" {
            reject(&mut g, cast);
            continue;
        }
        reject(&mut g, free(chosen, CastFace::Bestow));
        owned(&mut g, cast);
        reject(&mut g, Action::ChooseX { value: 1 });
        if g.legal_actions().contains(&Action::ChooseX { value: 0 }) {
            act(&mut g, Action::ChooseX { value: 0 });
        }
        pay(&mut g);
        assert_eq!(g.state.stack.last().unwrap().x.unwrap_or(0), 0);
        act(&mut g, Action::FinishResolutionCasts);
        settle(&mut g);
        assert_eq!(stats(&g, spell), (0, 1));
    }
}

#[test]
fn combat_damage_uses_the_actual_damaged_player_and_empty_hands_need_no_guess() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &guesses::WATCH)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let attacker = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let event = DamageEvent {
        source: g.damage_source(attacker),
        target: Target::Player(p),
        preventable: true,
        combat: true,
        amount: 1,
    };
    g.apply_damage_batch(&[DamageEvent {
        combat: false,
        ..event
    }]);
    assert!(g.state.pending_triggers.is_empty());
    let mut empty = g.clone();
    combat(&mut empty, attacker);
    assert_eq!(empty.state.pending, Pending::Priority);
    let spell = put(&mut g, p, "Hill Giant", Zone::Hand);
    g.apply_damage_batch(&[event]);
    g.prepare_triggers();
    pass_pair(&mut g);
    let chosen = g.object_ref(spell);
    act(&mut g, select(chosen));
    assert_eq!(g.actor(), Some(p));
    assert_eq!(g.observe(p).mana_value_guess.unwrap().chosen, Some(chosen));
    act(&mut g, Action::ChooseOptional { accept: false });
    reject(&mut g, free(chosen, CastFace::Normal));
    act(&mut g, Action::FinishResolutionCasts);
}
