//! Owned private look, actual damage threshold and ordinary land-play limits.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const SOURCE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::LookLibraryTopPlayFreeElseHand(
            AmountValue::DamageEventAmount,
        )],
    }],
    ..CardRules::EMPTY
};

fn reach_combat_offer(game: &mut Game, source: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card: source });
    act(game, Action::FinishAttackers);
    for _ in 0..24 {
        if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
            return;
        }
        choose(game, |a| {
            matches!(
                a,
                Action::Pass | Action::FinishBlockers | Action::PutTrigger { .. }
            )
        });
    }
    panic!("combat offer did not become pending");
}

fn free_cast(game: &Game, top: CardId) -> Action {
    Action::CastFreeDuringResolution {
        object: game.object_ref(top),
        face: CastFace::Normal,
    }
}

fn assert_private_look(game: &Game, player: Player, top: CardId) {
    let look = game.observe(player).library_cast_look.unwrap();
    assert_eq!(look.cards.len(), 1);
    assert_eq!(look.cards[0].reference, game.object_ref(top));
    let other = game.observe(player.other());
    assert!(other.library_cast_look.is_none());
    assert!(other.objects.iter().all(|card| card.id != top));
}

#[test]
fn damage_equal_to_mana_value_allows_the_spell_and_decline_is_a_private_move() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &SOURCE)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let underneath = put(&mut game, player, "Forest", Zone::Library);
        let top = put(&mut game, player, "Divination", Zone::Library);
        reach_combat_offer(&mut game, source);
        assert_eq!(game.state.players[player.other().index()].life, 17);
        assert_private_look(&game, player, top);
        let stale = free_cast(&game, underneath);
        reject(&mut game, stale);
        let root = game.snapshot();
        let before = game
            .legal_actions()
            .iter()
            .position(|a| *a == Action::FinishResolutionCasts)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(player, indexed.revision(), before)
            .unwrap();
        let mut passed = game.clone();
        act(&mut passed, Action::FinishResolutionCasts);
        assert_eq!(indexed.snapshot(), passed.snapshot());
        assert_eq!(passed.object_view(top).zone, Zone::Hand);
        assert_eq!(passed.top_library_card(player), Some(underneath));
        assert_eq!(
            passed.state.players[player.index()].cards_drawn_this_turn,
            0
        );
        assert!(passed.observe(player).library_cast_look.is_none());
        let public = passed.observe(player.other());
        assert!(public.library_cast_look.is_none());
        assert!(public.objects.iter().all(|card| card.id != top));
        assert!(!public.known_hand.contains(&passed.object_ref(top)));

        indexed.restore(&root).unwrap();
        let action = free_cast(&indexed, top);
        act(&mut indexed, action);
        if indexed.state.announcing.is_some() {
            pay(&mut indexed);
        }
        assert_eq!(
            indexed.state.stack.last().unwrap().cast.unwrap().method,
            CastMethod::Free
        );
        assert!(indexed.observe(player).library_cast_look.is_none());
        settle(&mut indexed);
        assert_eq!(indexed.object_view(top).zone, Zone::Graveyard);
        assert_eq!(
            indexed.state.players[player.index()].cards_drawn_this_turn,
            2
        );
        assert_eq!(game.object_view(top).zone, Zone::Library);
    }
}

#[test]
fn land_play_spends_the_turn_allowance_and_unaffordable_spell_falls_back_to_hand() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &SOURCE)]);
    let player = Player::P0;
    for (top_name, land_played) in [("Forest", false), ("Forest", true), ("Hill Giant", false)] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let top = put(&mut game, player, top_name, Zone::Library);
        game.state.land_played = land_played;
        reach_combat_offer(&mut game, source);
        assert_private_look(&game, player, top);
        let bad_cast = free_cast(&game, top);
        reject(&mut game, bad_cast);
        let land = Action::PlayLand { card: top };
        if top_name == "Forest" && !land_played {
            let mut off_turn = game.clone();
            off_turn.state.active = player.other();
            reject(&mut off_turn, land.clone());
            act(&mut game, land);
            assert_eq!(game.object_view(top).zone, Zone::Battlefield);
            assert!(game.state.land_played);
        } else {
            reject(&mut game, land);
            act(&mut game, Action::FinishResolutionCasts);
            assert_eq!(game.object_view(top).zone, Zone::Hand);
        }
        assert!(game.observe(player).library_cast_look.is_none());
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    }
}
