//! Exact cast cohorts, normal spell timing and shared one-use allowances.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const GRANT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileTopLibraryRemember {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(5),
            },
            Instruction::GrantRememberedExileSpellAllowance,
        ],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
const FORK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Ability)),
        &[Instruction::CopyTargetAbility { group: 0 }],
    ),
    ..CardRules::EMPTY
};
const AFFINITY_ATTACK: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileTopLibraryRemember {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(5),
            },
            Instruction::GrantRememberedArtifactAffinityAllowance,
        ],
    }],
    ..CardRules::EMPTY
};

fn activate(game: &mut Game, source: CardId) -> u64 {
    choose(game, |action| {
        matches!(
            action,
            Action::Activate { card, ability: 0, .. }
                | Action::AnnounceActivate { card, ability: 0, .. }
                if *card == source
        )
    });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    game.state.stack.last().unwrap().id
}

fn announce(game: &Game, card: CardId, allowance: u64, face: CastFace) -> Action {
    Action::AnnounceExileAllowance {
        object: game.object_ref(card),
        allowance,
        face,
        flash_surcharge: false,
    }
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn attack_affinity(game: &mut Game, source: CardId) -> u64 {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card: source });
    act(game, Action::FinishAttackers);
    game.state.stack.last().unwrap().id
}

#[test]
fn one_affinity_exile_attack_grants_the_selected_face_once_and_stacks_with_printed_affinity() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &AFFINITY_ATTACK)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let bow = put(&mut game, player, "Short Bow", Zone::Battlefield);
        put(&mut game, player, "Gingerbrute", Zone::Battlefield);
        put(&mut game, opponent, "Meteor Golem", Zone::Battlefield);
        let outsider = put(&mut game, player, "Memory Guardian", Zone::Exile);
        let hidden = put(&mut game, player, "Island", Zone::Library);
        let land = put(&mut game, player, "Mountain", Zone::Library);
        let nonartifact = put(&mut game, player, "Divination", Zone::Library);
        let garden = put(
            &mut game,
            player,
            "Balamb Garden, SeeD Academy // Balamb Garden, Airborne",
            Zone::Library,
        );
        let adventure = put(&mut game, player, "Glamdring, Foe-hammer", Zone::Library);
        let guardian = put(&mut game, player, "Memory Guardian", Zone::Library);
        let resolution = attack_affinity(&mut game, source);
        game.move_object(source, Zone::Graveyard);
        settle(&mut game);

        let visible = game.observe(opponent);
        let [allowance] = visible.paid_exile_allowances.as_slice() else {
            panic!("one public exile cohort");
        };
        assert_eq!(allowance.resolution, resolution);
        assert_eq!(allowance.expiry, ExilePlayExpiry::Turn(game.state.turn));
        assert_eq!(allowance.objects.len(), 5);
        for card in [land, nonartifact, garden, adventure, guardian] {
            assert!(allowance.objects.contains(&game.object_ref(card)));
            assert!(visible.objects.iter().any(|row| {
                row.id == card && row.zone == Zone::Exile && row.card == game.object_view(card).card
            }));
        }
        assert!(!visible.objects.iter().any(|row| row.id == hidden));
        let id = allowance.id;
        let cast_guardian = announce(&game, guardian, id, CastFace::Normal);
        let cast_adventure_front = announce(&game, adventure, id, CastFace::Normal);
        reject(&mut game, cast_guardian.clone());
        game.state.step = Step::Main2;
        for (invalid, face) in [
            (outsider, CastFace::Normal),
            (land, CastFace::Normal),
            (nonartifact, CastFace::Normal),
            (garden, CastFace::Normal),
            (garden, CastFace::Back),
            (adventure, CastFace::Adventure),
        ] {
            let action = announce(&game, invalid, id, face);
            reject(&mut game, action);
        }
        assert!(game.legal_actions().contains(&cast_adventure_front));

        let mut independent = game.clone();
        let adventure_ref = independent.object_ref(adventure);
        independent.grant_exile_play_permission(player, adventure_ref, false);
        independent.state.players[player.index()].mana = [0; 6];
        reject(&mut independent, Action::AnnounceExile { card: adventure });
        assert!(independent.legal_actions().contains(&cast_adventure_front));
        independent.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2];
        act(&mut independent, Action::AnnounceExile { card: adventure });
        pay(&mut independent);
        assert!(
            !independent
                .state
                .stack
                .last()
                .unwrap()
                .cast
                .unwrap()
                .artifact_affinity
        );
        assert_eq!(independent.observe(player).paid_exile_allowances[0].id, id);

        game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 0];
        let mut underfunded = game.clone();
        underfunded.move_object(bow, Zone::Graveyard);
        reject(&mut underfunded, cast_guardian.clone());
        let mut reincarnated = game.clone();
        reincarnated.move_object(guardian, Zone::Graveyard);
        reincarnated.move_object(guardian, Zone::Exile);
        reject(&mut reincarnated, cast_guardian.clone());
        let current = announce(&reincarnated, guardian, id, CastFace::Normal);
        reject(&mut reincarnated, current);

        let mut failed = game.clone();
        failed.state.cast_rollback = Some(Box::new(cast_rollback::CastRollback::new(
            failed.state.clone(),
            player,
            guardian,
        )));
        act(&mut failed, cast_guardian.clone());
        failed.finish_cast_rollback(false);
        assert_eq!(failed.object_view(guardian).zone, Zone::Exile);
        assert!(failed.legal_actions().contains(&cast_guardian));
        let checkpoint = game.snapshot();
        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == cast_guardian)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, revision, index).unwrap();
        act(&mut game, cast_guardian);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.observe(opponent).announcing_exile_allowance, Some(id));
        indexed.restore(&checkpoint).unwrap();
        assert_eq!(
            indexed.apply_index(player, revision, index),
            Err(Error::StaleRevision)
        );
        pay(&mut game);
        let receipt = game.state.stack.last().unwrap().cast.unwrap();
        assert!(receipt.artifact_affinity);
        assert_eq!(receipt.payment, [0, 1, 0, 0, 0, 0]);
        assert!(game.observe(player).paid_exile_allowances.is_empty());
        settle(&mut game);
        reject(&mut game, cast_adventure_front);
    }
}

#[test]
fn one_affinity_exile_supports_scalar_x_until_cleanup() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &AFFINITY_ATTACK)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    put(&mut game, player, "Short Bow", Zone::Battlefield);
    put(&mut game, player, "Gingerbrute", Zone::Battlefield);
    let walker = put(&mut game, player, "Marketback Walker", Zone::Library);
    attack_affinity(&mut game, source);
    settle(&mut game);
    game.state.step = Step::Main2;
    game.state.players[player.index()].mana = [0; 6];
    let id = game.observe(player).paid_exile_allowances[0].id;
    let cast_walker = announce(&game, walker, id, CastFace::Normal);

    let mut unused = game.clone();
    unused.state.step = Step::End;
    pass_pair(&mut unused);
    assert_eq!(unused.state.active, player.other());
    assert!(unused.observe(player).paid_exile_allowances.is_empty());
    assert_eq!(unused.object_view(walker).zone, Zone::Exile);

    act(&mut game, cast_walker);
    assert_eq!(
        game.x_choice().unwrap().intervals,
        vec![XInterval {
            minimum: 0,
            maximum: 1
        }]
    );
    reject(&mut game, Action::ChooseX { value: 2 });
    act(&mut game, Action::ChooseX { value: 1 });
    pay(&mut game);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().payment,
        [0; 6]
    );
    settle(&mut game);
    assert_eq!(stats(&game, walker), (1, 1));
}

#[test]
fn paid_exile_allowance_qualifies_selected_faces_and_spends_on_the_committed_cast() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &GRANT)]);
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let source_ref = game.object_ref(source);
    let outsider = put(&mut game, player, "Lightning Strike", Zone::Exile);
    let land = put(&mut game, player, "Mountain", Zone::Library);
    let creature = put(&mut game, player, "Bear Cub", Zone::Library);
    let adventure = put(&mut game, player, "Questing Druid", Zone::Library);
    let sorcery = put(&mut game, player, "Divination", Zone::Library);
    let instant = put(&mut game, player, "Lightning Strike", Zone::Library);
    let counter = put(&mut game, enemy, "Cancel", Zone::Hand);
    let resolution = activate(&mut game, source);
    game.move_object(source, Zone::Graveyard);
    settle(&mut game);
    let observation = game.observe(player);
    let [grant] = observation.paid_exile_allowances.as_slice() else {
        panic!("one cast allowance");
    };
    assert_eq!((grant.source, grant.resolution), (source_ref, resolution));
    assert_eq!(grant.objects.len(), 5);
    let id = grant.id;
    for card in [land, creature, adventure, sorcery, instant] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
        assert!(grant.objects.contains(&game.object_ref(card)));
    }
    for invalid in [outsider, land, creature, adventure] {
        let action = announce(&game, invalid, id, CastFace::Normal);
        reject(&mut game, action);
    }
    reject(&mut game, Action::AnnounceExile { card: instant });
    reject(&mut game, Action::PlayLand { card: land });
    let strike = announce(&game, instant, id, CastFace::Normal);
    let draw = announce(&game, sorcery, id, CastFace::Normal);
    let mut inset = game.clone();
    inset.state.players[player.index()].mana = [0, 0, 0, 1, 0, 1];
    let action = announce(&inset, adventure, id, CastFace::Adventure);
    act(&mut inset, action);
    pay(&mut inset);
    assert_eq!(
        inset.state.stack.last().unwrap().cast.unwrap().face,
        CastFace::Adventure
    );
    assert!(inset.observe(player).paid_exile_allowances.is_empty());

    let mut different_incarnation = game.clone();
    different_incarnation.move_object(instant, Zone::Graveyard);
    different_incarnation.move_object(instant, Zone::Exile);
    reject(&mut different_incarnation, strike.clone());
    let fresh = announce(&different_incarnation, instant, id, CastFace::Normal);
    reject(&mut different_incarnation, fresh);

    let mut off_turn = game.clone();
    off_turn.state.active = enemy;
    off_turn.state.step = Step::End;
    assert!(off_turn.legal_actions().contains(&strike));
    reject(&mut off_turn, draw.clone());
    off_turn.state.players[player.index()].mana = [0; 6];
    reject(&mut off_turn, strike.clone());
    assert_eq!(off_turn.observe(player).paid_exile_allowances[0].id, id);

    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 1];
    let mut independent = game.clone();
    let instant_ref = independent.object_ref(instant);
    independent.grant_exile_play_permission(player, instant_ref, false);
    act(&mut independent, Action::AnnounceExile { card: instant });
    act(
        &mut independent,
        Action::ChooseTarget {
            target: Target::Player(enemy),
        },
    );
    pay(&mut independent);
    assert_eq!(independent.observe(player).paid_exile_allowances[0].id, id);

    let mut failed = game.clone();
    let blocker = put(&mut failed, player, "Banishing Light", Zone::Battlefield);
    let prisoner = put(&mut failed, enemy, "Bear Cub", Zone::Exile);
    failed.state.exile_links.push(ExileLink {
        source: failed.object_ref(blocker),
        exiled: failed.object_ref(prisoner),
        return_zone: Zone::Battlefield,
        ability_origin: None,
    });
    act(&mut failed, strike.clone());
    assert!(failed.state.cast_rollback.is_some());
    failed.finish_cast_rollback(false);
    assert_eq!(failed.object_view(instant).zone, Zone::Exile);
    assert_eq!(failed.observe(player).paid_exile_allowances[0].id, id);
    assert!(failed.legal_actions().contains(&strike));

    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == strike)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, strike.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.observe(player).announcing_exile_allowance, Some(id));
    assert_eq!(game.observe(enemy).announcing_exile_allowance, Some(id));
    assert_eq!(game.observe(player).paid_exile_allowances[0].id, id);
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.object_view(instant).zone, Zone::Exile);
    assert!(indexed.legal_actions().contains(&strike));

    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(enemy),
        },
    );
    pay(&mut game);
    let receipt = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(
        (receipt.origin, receipt.method),
        (Zone::Exile, CastMethod::Normal)
    );
    assert_eq!(receipt.payment, [0, 0, 0, 1, 0, 1]);
    assert!(game.observe(player).paid_exile_allowances.is_empty());
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Spell(instant)));
    settle(&mut game);
    assert_eq!(game.object_view(instant).zone, Zone::Graveyard);
    game.state.players[player.index()].mana = [8; 6];
    reject(&mut game, draw);
}

#[test]
fn copied_and_repeated_activations_own_separate_cohorts_and_the_same_turn_boundary() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &GRANT),
        (Card::from_name("Opt").unwrap(), &FORK),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let fork = put(&mut game, player, "Opt", Zone::Hand);
    let mut spells = Vec::new();
    for _ in 0..3 {
        for _ in 0..4 {
            put(&mut game, player, "Forest", Zone::Library);
        }
        spells.push(put(&mut game, player, "Divination", Zone::Library));
    }
    let first = activate(&mut game, source);
    let second = activate(&mut game, source);
    cast(&mut game, fork, Some(Target::Stack(second)));
    pass_pair(&mut game);
    let copy = game.state.stack.last().unwrap().id;
    assert!(game.state.stack.last().unwrap().is_copy);
    assert_ne!(second, copy);
    settle(&mut game);

    let view = game.observe(player);
    let cohorts = &view.paid_exile_allowances;
    assert_eq!(cohorts.len(), 3);
    for (grant, (resolution, spell)) in cohorts
        .iter()
        .zip([copy, second, first].into_iter().zip(spells.iter().rev()))
    {
        assert_eq!(grant.resolution, resolution);
        assert_eq!(grant.expiry, ExilePlayExpiry::EndOfNextTurn);
        assert!(grant.objects.contains(&game.object_ref(*spell)));
    }
    let allowed = announce(&game, spells[2], cohorts[0].id, CastFace::Normal);
    let cross = announce(&game, spells[2], cohorts[1].id, CastFace::Normal);
    reject(&mut game, cross);
    act(&mut game, allowed);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.observe(player).paid_exile_allowances.len(), 2);

    game.state.step = Step::End;
    pass_pair(&mut game);
    assert_eq!(game.state.active, player.other());
    assert!(
        game.observe(player)
            .paid_exile_allowances
            .iter()
            .all(|grant| { grant.expiry == ExilePlayExpiry::EndOfNextTurn })
    );
    game.state.step = Step::End;
    pass_pair(&mut game);
    assert_eq!(game.state.active, player);
    let next_turn = game.state.turn;
    assert!(
        game.observe(player)
            .paid_exile_allowances
            .iter()
            .all(|grant| { grant.expiry == ExilePlayExpiry::Turn(next_turn) })
    );
    game.state.step = Step::Main1;
    game.state.players[player.index()].mana = [8; 6];
    let in_time = announce(&game, spells[1], cohorts[1].id, CastFace::Normal);
    assert!(game.legal_actions().contains(&in_time));
    game.state.step = Step::End;
    pass_pair(&mut game);
    assert!(game.observe(player).paid_exile_allowances.is_empty());
    assert_eq!(game.object_view(spells[1]).zone, Zone::Exile);
}
