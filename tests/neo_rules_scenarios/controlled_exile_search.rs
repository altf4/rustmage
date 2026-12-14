//! Kotose remembers only cards actually exiled by one resolution.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const RAID: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 0,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::Nonbasic,
        })),
        program: &[
            Instruction::ExileGraveTargetAndRememberSameNameSearch,
            Instruction::GrantRememberedPlayWhileSourceControlled,
        ],
    }],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}
fn pick(game: &Game, id: CardId) -> Action {
    Action::SelectResolutionExile {
        object: game.object_ref(id),
    }
}
fn cast_from(game: &Game, id: CardId, allowance: u64) -> Action {
    Action::AnnounceExileAllowance {
        object: game.object_ref(id),
        allowance,
        face: CastFace::Normal,
        flash_surcharge: false,
    }
}

#[test]
fn target_is_mandatory_copies_optional_and_one_spell_can_use_any_color_of_mana() {
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &RAID)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let enemy = player.other();
        let target = put(&mut game, enemy, "Hill Giant", Zone::Graveyard);
        let grave = put(&mut game, enemy, "Hill Giant", Zone::Graveyard);
        let hand = put(&mut game, enemy, "Hill Giant", Zone::Hand);
        let library = put(&mut game, enemy, "Hill Giant", Zone::Library);
        let other = put(&mut game, enemy, "Bear Cub", Zone::Hand);
        let own = put(&mut game, player, "Hill Giant", Zone::Graveyard);
        let basic = put(&mut game, enemy, "Forest", Zone::Graveyard);
        let source = put(&mut game, player, "Goblin Piker", Zone::Hand);
        cast(&mut game, source, None);
        pass_pair(&mut game);
        for invalid in [basic, own] {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(invalid),
                },
            );
        }
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        let mut departed = game.clone();
        departed.move_object(source, Zone::Graveyard);
        pass_pair(&mut departed);
        act(&mut departed, Action::FinishSearch);
        assert_eq!(departed.object_view(target).zone, Zone::Exile);
        assert!(departed.observe(player).paid_exile_allowances.is_empty());
        pass_pair(&mut game);
        assert_eq!(game.object_view(target).zone, Zone::Exile);
        assert!(game.observe(enemy).effect_choice.is_none());
        let inspected = game
            .observe(player)
            .effect_choice
            .unwrap()
            .inspected_cards
            .unwrap();
        assert!(
            inspected
                .iter()
                .any(|card| card.reference == game.object_ref(other))
        );
        for invalid in [other, own, target] {
            let a = pick(&game, invalid);
            reject(&mut game, a);
        }
        assert!(game.legal_actions().contains(&pick(&game, grave)));
        for id in [hand, library] {
            let a = pick(&game, id);
            act(&mut game, a.clone());
            reject(&mut game, a);
        }
        let before = game.snapshot();
        let action = Action::FinishSearch;
        let index = game
            .legal_actions()
            .iter()
            .position(|a| a == &action)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        let grant = game.observe(player).paid_exile_allowances.remove(0);
        assert_eq!(grant.remaining, 1);
        assert_eq!(grant.objects.len(), 3);
        assert_eq!(game.object_view(grave).zone, Zone::Graveyard);
        game.state.players[player.index()].mana = [0, 0, 0, 0, 4, 0];
        let play = cast_from(&game, library, grant.id);
        let alternate = cast_from(&game, target, grant.id);
        let mut changed = game.clone();
        let source_ref = changed.object_ref(source);
        let mut blanked = game.clone();
        blanked.remove_abilities_exact(
            &[source_ref],
            source_ref,
            player,
            AnimationDuration::Permanent,
        );
        assert!(blanked.legal_actions().contains(&play));
        changed.record_control(source_ref, enemy, None);
        changed.record_control(source_ref, player, None);
        reject(&mut changed, play.clone());
        assert!(changed.observe(player).paid_exile_allowances.is_empty());
        let mut phased = game.clone();
        phased.phase_out_batch(&[source]);
        assert!(phased.observe(player).paid_exile_allowances.is_empty());
        act(&mut game, play);
        let purpose = game.purpose_for_item(&game.state.announcing.as_ref().unwrap().item);
        let payment =
            cast_origins::payment_requirements(&game, player, purpose, [0, 0, 0, 1, 0, 1], 0);
        assert_eq!((payment.required, payment.generic), ([0, 0, 0, 0, 0, 1], 1));
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(library).controller, player);
        assert_eq!(game.object_view(library).owner, enemy);
        reject(&mut game, alternate);
        assert!(game.observe(player).paid_exile_allowances.is_empty());
        game.restore(&before).unwrap();
        assert_eq!(game.object_view(library).zone, Zone::Library);
    }
}

#[test]
fn nonbasic_land_can_use_the_only_play_of_the_batch() {
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &RAID)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let first = put(&mut game, player.other(), "Evolving Wilds", Zone::Graveyard);
    let second = put(&mut game, player.other(), "Evolving Wilds", Zone::Hand);
    let source = put(&mut game, player, "Goblin Piker", Zone::Hand);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(first),
        },
    );
    pass_pair(&mut game);
    let a = pick(&game, second);
    act(&mut game, a);
    act(&mut game, Action::FinishSearch);
    let grant = game.observe(player).paid_exile_allowances.remove(0);
    let land = Action::PlayExileAllowanceLand {
        object: game.object_ref(second),
        allowance: grant.id,
    };
    act(&mut game, land);
    assert_eq!(game.object_view(second).zone, Zone::Battlefield);
    assert_eq!(game.object_view(second).controller, player);
    assert!(game.observe(player).paid_exile_allowances.is_empty());
}
