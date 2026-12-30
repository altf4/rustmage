use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const PLAY_ONE_ON_DEATH: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(2),
                result: LibraryExile::Remember,
            },
            Instruction::GrantRememberedExilePlayAllowanceUntilNextEndStep,
        ],
    }],
    ..CardRules::EMPTY
};

fn announce_spell(game: &Game, card: CardId, allowance: u64) -> Action {
    Action::AnnounceExileAllowance {
        object: game.object_ref(card),
        allowance,
        face: CastFace::Normal,
        flash_surcharge: false,
    }
}

fn play_land(game: &Game, card: CardId, allowance: u64) -> Action {
    Action::PlayExileAllowanceLand {
        object: game.object_ref(card),
        allowance,
    }
}

fn resolve_death(game: &mut Game, source: CardId) {
    game.move_object(source, Zone::Graveyard);
    game.prepare_triggers();
    settle(game);
}

#[test]
fn a_land_and_a_creature_spell_share_one_exact_play_permission() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PLAY_ONE_ON_DEATH)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let source_ref = game.object_ref(source);
        let land = put(&mut game, player, "Island", Zone::Library);
        let creature = put(&mut game, player, "Bear Cub", Zone::Library);
        let cancel = put(&mut game, player.other(), "Cancel", Zone::Hand);
        let outsider = put(&mut game, player, "Forest", Zone::Exile);
        resolve_death(&mut game, source);
        let grant = game.observe(player).paid_exile_allowances[0].clone();
        assert_eq!(grant.source, source_ref);
        assert_eq!(grant.expiry, ExilePlayExpiry::StartOfNextEndStep(player));
        assert!(grant.allow_all_card_types);
        let land_play = play_land(&game, land, grant.id);
        let spell = announce_spell(&game, creature, grant.id);
        let wrong = play_land(&game, outsider, grant.id);
        reject(&mut game, wrong);
        reject(&mut game, Action::PlayLand { card: land });
        reject(&mut game, Action::AnnounceExile { card: creature });

        let mut changed = game.clone();
        changed.move_object(land, Zone::Graveyard);
        changed.move_object(land, Zone::Exile);
        reject(&mut changed, land_play.clone());
        let changed_play = play_land(&changed, land, grant.id);
        reject(&mut changed, changed_play);
        assert!(changed.legal_actions().contains(&spell));

        let mut ordinary = game.clone();
        ordinary.grant_exile_play_permission(player, game.object_ref(land), false);
        act(&mut ordinary, Action::PlayLand { card: land });
        assert_eq!(
            ordinary.observe(player).paid_exile_allowances[0].id,
            grant.id
        );
        assert!(ordinary.legal_actions().contains(&spell));

        let saved = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == land_play)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, land_play.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.object_view(land).zone, Zone::Battlefield);
        assert!(game.observe(player).paid_exile_allowances.is_empty());
        reject(&mut game, spell.clone());
        game.restore(&saved).unwrap();

        let mut aborted = game.clone();
        let linker = put(&mut aborted, player, "Banishing Light", Zone::Battlefield);
        let returned = put(&mut aborted, player.other(), "Bear Cub", Zone::Exile);
        aborted.state.exile_links.push(ExileLink {
            source: aborted.object_ref(linker),
            exiled: aborted.object_ref(returned),
            return_zone: Zone::Battlefield,
            ability_origin: None,
        });
        act(&mut aborted, spell.clone());
        assert_eq!(
            aborted.observe(player).announcing_exile_allowance,
            Some(grant.id)
        );
        assert!(aborted.state.cast_rollback.is_some());
        assert!(aborted.state.stack.is_empty());
        aborted.finish_cast_rollback(false);
        assert_eq!(aborted.object_view(creature).zone, Zone::Exile);
        assert!(aborted.legal_actions().contains(&spell));
        assert!(aborted.legal_actions().contains(&land_play));

        act(&mut game, spell);
        pay(&mut game);
        assert!(game.observe(player).paid_exile_allowances.is_empty());
        let packet = game.state.stack.last().unwrap();
        let receipt = packet.cast.unwrap();
        assert_eq!(
            (receipt.origin, receipt.method),
            (Zone::Exile, CastMethod::Normal)
        );
        act(&mut game, Action::Pass);
        cast(&mut game, cancel, Some(Target::Spell(creature)));
        settle(&mut game);
        assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
        reject(&mut game, land_play);
    }
}

#[test]
fn each_death_owns_a_batch_until_the_beneficiary_next_enters_an_end_step() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PLAY_ONE_ON_DEATH)]);
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(enemy);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let second_land = put(&mut game, player, "Island", Zone::Library);
    let second_spell = put(&mut game, player, "Opt", Zone::Library);
    let first_land = put(&mut game, player, "Mountain", Zone::Library);
    let first_spell = put(&mut game, player, "Lightning Strike", Zone::Library);
    resolve_death(&mut game, source);
    game.move_object(source, Zone::Battlefield);
    resolve_death(&mut game, source);

    let view = game.observe(player);
    let grants = &view.paid_exile_allowances;
    assert_eq!(grants.len(), 2);
    assert_ne!(grants[0].source, grants[1].source);
    assert_ne!(grants[0].resolution, grants[1].resolution);
    assert_eq!(grants[0].source.card, grants[1].source.card);
    game.state.priority = player;
    let first = play_land(&game, first_land, grants[0].id);
    let cross = play_land(&game, first_land, grants[1].id);
    let second = play_land(&game, second_land, grants[1].id);
    let timely = announce_spell(&game, second_spell, grants[1].id);
    let instant = announce_spell(&game, first_spell, grants[0].id);
    reject(&mut game, first.clone());
    assert!(game.legal_actions().contains(&instant));

    game.begin_step(Step::End);
    assert_eq!(game.observe(player).paid_exile_allowances.len(), 2);
    game.finish_cleanup();
    game.begin_step(Step::Main1);
    game.state.players[player.index()].mana = [8; 6];
    assert_eq!(game.state.active, player);
    reject(&mut game, cross);
    assert!(game.legal_actions().contains(&first));
    assert!(game.legal_actions().contains(&second));
    act(&mut game, first);
    assert_eq!(
        game.observe(player).paid_exile_allowances[0].id,
        grants[1].id
    );
    reject(&mut game, second);
    assert!(game.legal_actions().contains(&timely));

    game.begin_step(Step::End);
    assert!(game.observe(player).paid_exile_allowances.is_empty());
    reject(&mut game, timely);
}
