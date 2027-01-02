use crate::{
    activation,
    flows::{advance, attack},
    forks::branch,
    passes, pay_if_pending,
    support::*,
    target_card,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

#[test]
fn aetherling_returns_only_the_exiled_incarnation_to_its_owner() {
    let mut g = scenario(P);
    let id = put(&mut g, Q, "Aetherling", Battlefield);
    let start = g.object_ref(id);
    g.change_controller(start, P);
    assert_eq!(g.object_view(id).controller, P);
    g.state.players[0].mana = [0, 1, 0, 0, 0, 0];
    branch(&mut g, activation(id, 0));
    pay(&mut g);
    let mut stolen = g.clone();
    stolen.move_object(id, Exile);
    for game in [&mut g, &mut stolen] {
        settle(game);
        assert_eq!(game.object_view(id).zone, Exile);
        advance(game, |g| g.state.pending == Pending::Attackers);
        act(game, Action::FinishAttackers);
        advance(game, |g| g.state.step == Step::End);
    }
    assert!(stolen.state.stack.is_empty());
    assert_eq!(stolen.object_view(id).zone, Exile);
    assert_eq!(g.state.stack.len(), 1);
    let mut moved = g.clone();
    moved.move_object(id, Hand);
    moved.move_object(id, Exile);
    settle(&mut moved);
    assert_eq!(moved.object_view(id).zone, Exile);
    settle(&mut g);
    assert_eq!(g.object_view(id).zone, Battlefield);
    assert_eq!(g.object_view(id).controller, Q);
    assert_ne!(g.object_ref(id), start);
}

#[test]
fn aetherling_pumps_both_ways_and_slips_past_a_blocker_only_for_the_turn() {
    let mut g = scenario(P);
    let id = put(&mut g, P, "Aetherling", Battlefield);
    let blocker = put(&mut g, Q, "Hill Giant", Battlefield);
    let use_ability = |g: &mut Game, n| {
        act(g, activation(id, n));
        pay(g);
        settle(g);
    };
    assert_eq!(stats(&g, id), (4, 5));
    use_ability(&mut g, 2);
    assert_eq!(stats(&g, id), (5, 4));
    let mut low = g.clone();
    for _ in 0..6 {
        use_ability(&mut low, 3);
    }
    assert_eq!(stats(&low, id), (-1, 10));
    use_ability(&mut g, 1);
    attack(&mut g, id);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    reject(
        &mut g,
        Action::Block {
            blocker,
            attacker: id,
        },
    );
    act(&mut g, Action::FinishBlockers);
    advance(&mut g, |g| g.state.step == Step::Main2);
    assert_eq!(g.state.players[1].life, 15);
    g.finish_cleanup();
    assert_eq!(stats(&g, id), (4, 5));
    assert!(!g.keywords(id).contains(Keywords::CANT_BE_BLOCKED));
}

fn answer(g: &mut Game, accept: bool) {
    branch(g, Action::ChooseOptional { accept });
}

#[test]
fn hidden_strings_untaps_through_runners_bane_and_casts_a_fresh_copy_on_combat_damage() {
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Bear Cub", Battlefield);
    let spell = put(&mut g, P, "Hidden Strings", Hand);
    reject(&mut g, Action::AnnounceCast { card: spell });
    let bane = put(&mut g, P, "Runner's Bane", Hand);
    cast(&mut g, bane, Some(Target::Card(bear)));
    settle(&mut g);
    assert!(g.object_view(bear).tapped);
    let target = put(&mut g, Q, "Hill Giant", Battlefield);
    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, target_card(bear));
    reject(&mut g, Action::FinishTargets);
    reject(&mut g, target_card(bear));
    branch(&mut g, target_card(target));
    pay(&mut g);
    let mut stale = g.clone();
    stale.move_object(target, Exile);
    stale.move_object(bear, Exile);
    settle(&mut stale);
    assert_eq!(stale.object_view(spell).zone, Graveyard);
    let mut one = g.clone();
    one.move_object(target, Exile);
    passes(&mut one);
    answer(&mut one, false);
    assert!(one.object_view(bear).tapped);
    answer(&mut one, false);
    assert_eq!(one.object_view(spell).zone, Graveyard);
    passes(&mut g);
    answer(&mut g, true);
    assert!(!g.object_view(bear).tapped);
    assert!(!g.object_view(target).tapped);
    answer(&mut g, true);
    assert!(g.object_view(target).tapped);
    let bearer = g.object_ref(bear);
    branch(&mut g, Action::ChooseEffectObject { object: bearer });
    assert_eq!(g.object_view(spell).zone, Exile);
    let original = g.object_ref(spell);
    attack(&mut g, bear);
    advance(&mut g, |g| g.state.step == Step::CombatDamage);
    assert_eq!(g.state.players[1].life, 18);
    assert_eq!(g.state.stack.len(), 1);
    passes(&mut g);
    let copy = g.observe(P).resolution_free_casts.unwrap().remaining[0];
    assert_ne!(copy.card, spell);
    branch(
        &mut g,
        Action::CastExiledDuringResolution {
            object: copy,
            face: CastFace::Normal,
        },
    );
    act(&mut g, target_card(bear));
    act(&mut g, target_card(bane));
    pay_if_pending(&mut g);
    let cast = g.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(cast.origin, Exile);
    assert_eq!(cast.method, CastMethod::Free);
    assert_eq!(cast.payment, [0; 6]);
    passes(&mut g);
    answer(&mut g, true);
    answer(&mut g, false);
    assert!(!g.object_view(bear).tapped && !g.object_view(bane).tapped);
    assert_eq!(g.state.pending, Pending::Priority);
    assert_eq!(g.observe(Q).temporary_abilities.len(), 1);
    assert_eq!(g.object_ref(spell), original);
    g.move_object(bear, Hand);
    assert!(g.observe(P).temporary_abilities.is_empty());
    assert_eq!(g.object_ref(spell), original);
}

#[test]
fn trait_doctoring_replaces_a_color_or_land_word_then_offers_cipher() {
    for land in [false, true] {
        let mut g = scenario(P);
        let drake = put(&mut g, P, "Cerulean Drake", Battlefield);
        let plains = put(&mut g, P, "Plains", Battlefield);
        let spell = put(&mut g, P, "Trait Doctoring", Hand);
        let target = if land { plains } else { drake };
        cast(&mut g, spell, Some(Target::Card(target)));
        passes(&mut g);
        if land {
            branch(
                &mut g,
                Action::ReplaceLandWord {
                    from: BasicLandType::Plains,
                    to: BasicLandType::Island,
                },
            );
            assert!(g.has_subtype(plains, "Island"));
            assert!(!g.has_subtype(plains, "Plains"));
            assert_eq!(g.object_view(plains).name, "Plains");
        } else {
            branch(
                &mut g,
                Action::ReplaceColorWord {
                    from: ChoiceColor::Red,
                    to: ChoiceColor::Green,
                },
            );
            assert!(!g.keywords(drake).contains(Keywords::PROTECTION_RED));
            assert!(g.keywords(drake).contains(Keywords::PROTECTION_GREEN));
        }
        let object = g.object_ref(drake);
        branch(&mut g, Action::ChooseEffectObject { object });
        assert_eq!(g.object_view(spell).zone, Exile);
        if land {
            g.state.players[0].mana = [0; 6];
            branch(&mut g, Action::TapMana { card: plains });
            assert_eq!(g.state.players[0].mana, [0, 1, 0, 0, 0, 0]);
        }
        g.finish_cleanup();
        assert!(g.has_subtype(plains, "Plains"));
        assert!(!g.has_subtype(plains, "Island"));
        assert!(g.keywords(drake).contains(Keywords::PROTECTION_RED));
        assert!(!g.keywords(drake).contains(Keywords::PROTECTION_GREEN));
        let grants = g.observe(Q).temporary_abilities;
        assert_eq!(grants.len(), 1);
        assert!(grants[0].encoded && grants[0].recipient == object);
    }
}
