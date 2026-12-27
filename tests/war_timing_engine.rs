//! Rule-level WAR spell timing, independent of catalogue admission.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const TIMING_RESTRICTION: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentSorceryTimingOnly],
    }],
    ..CardRules::EMPTY
};

const SORCERY_FLASH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GrantCastAsThoughFlash {
            kinds: 4,
            duration: CastFlashDuration::UntilControllerNextTurn,
        }],
    ),
    ..CardRules::EMPTY
};

const ANY_FLASH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GrantCastAsThoughFlash {
            kinds: 0,
            duration: CastFlashDuration::UntilCleanup,
        }],
    ),
    ..CardRules::EMPTY
};

const FREE_OFFER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CastFilteredHandFree(CastFilter::Any)],
    ),
    ..CardRules::EMPTY
};

const STACK_COPIER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        targets: one(TargetRule::Spell),
        program: &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost::ZERO,
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn wait_for(game: &mut Game, ready: impl Fn(&Game) -> bool) {
    for _ in 0..64 {
        if ready(game) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("turn or priority did not arrive");
}

#[test]
fn sorcery_timing_restriction_blocks_spells_outside_actual_empty_stack_priority() {
    let restriction = named("Hill Giant");
    let _rules = fixture_rules::activate(&[(restriction, &TIMING_RESTRICTION)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let provider = spawn(&mut game, player.other(), restriction, Zone::Battlefield);
        let first = put(&mut game, player, "Opt", Zone::Hand);
        let second = put(&mut game, player, "Opt", Zone::Hand);
        let island = put(&mut game, player, "Island", Zone::Battlefield);
        game.state.players[player.index()].mana = [0; 6];
        let begin = Action::AnnounceCast { card: first };

        // An allowed main-phase cast remains fundable by an untapped land.
        let mut no_mana = game.clone();
        no_mana.state.objects[island as usize].tapped = true;
        reject(&mut no_mana, begin.clone());
        let checkpoint = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == begin)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, begin.clone());
        assert_eq!(indexed.snapshot(), game.snapshot());
        indexed.restore(&checkpoint).unwrap();
        act(&mut indexed, begin.clone());
        assert_eq!(indexed.snapshot(), game.snapshot());
        act(&mut game, Action::TapMana { card: island });
        pay(&mut game);
        assert_eq!(game.object_view(first).zone, Zone::Stack);

        game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 0];
        let response = Action::AnnounceCast { card: second };
        reject(&mut game, response.clone());

        indexed.restore(&checkpoint).unwrap();
        indexed.state.step = Step::End;
        reject(&mut indexed, begin.clone());
        indexed.state.step = Step::Main1;
        indexed.state.active = player.other();
        reject(&mut indexed, begin.clone());
        indexed.move_object(provider, Zone::Graveyard);
        assert!(indexed.legal_actions().contains(&begin));
    }
}

#[test]
fn sorcery_timing_restriction_declines_resolution_casts_but_allows_placed_copies() {
    let player = Player::P0;
    let restriction = named("Hill Giant");
    let offer = named("Opt");
    let copier = named("Bear Cub");
    let _rules = fixture_rules::activate(&[
        (restriction, &TIMING_RESTRICTION),
        (offer, &FREE_OFFER),
        (copier, &STACK_COPIER),
    ]);
    let mut game = scenario(player);
    spawn(&mut game, player.other(), restriction, Zone::Battlefield);
    let offered = put(&mut game, player, "Divination", Zone::Hand);
    let offering = spawn(&mut game, player, offer, Zone::Hand);
    let copy_source = spawn(&mut game, player, copier, Zone::Battlefield);
    let proposal = Action::CastFreeDuringResolution {
        object: game.object_ref(offered),
        face: CastFace::Normal,
    };

    let mut unrestricted = game.clone();
    let provider = unrestricted
        .observe(player)
        .objects
        .iter()
        .find(|object| object.card == restriction && object.zone == Zone::Battlefield)
        .unwrap()
        .id;
    unrestricted.move_object(provider, Zone::Graveyard);
    cast(&mut unrestricted, offering, None);
    pass_pair(&mut unrestricted);
    assert!(unrestricted.legal_actions().contains(&proposal));

    cast(&mut game, offering, None);
    let activate = Action::AnnounceActivate {
        card: copy_source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    act(&mut game, activate);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(offering),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    pass_pair(&mut game);
    assert!(game.state.stack.last().unwrap().is_copy);
    assert_eq!(game.state.stack.len(), 2);
    pass_pair(&mut game);
    reject(&mut game, proposal.clone());
    if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut game, Action::FinishResolutionCasts);
    }
    pass_pair(&mut game);
    reject(&mut game, proposal);
    if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut game, Action::FinishResolutionCasts);
    }
    assert_eq!(game.object_view(offered).zone, Zone::Hand);
    assert_eq!(game.object_view(offering).zone, Zone::Graveyard);
}

#[test]
fn temporary_flash_uses_exact_spell_kinds_and_the_granting_players_next_turn() {
    let sorcery_grant = named("Shock");
    let all_grant = named("Opt");
    let _rules =
        fixture_rules::activate(&[(sorcery_grant, &SORCERY_FLASH), (all_grant, &ANY_FLASH)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let narrow = spawn(&mut game, player, sorcery_grant, Zone::Hand);
    let broad = spawn(&mut game, player, all_grant, Zone::Hand);
    let sorcery = put(&mut game, player, "Divination", Zone::Hand);
    let creature = put(&mut game, player, "Bear Cub", Zone::Hand);
    let land = put(&mut game, player, "Forest", Zone::Hand);
    let cast_sorcery = Action::AnnounceCast { card: sorcery };
    let cast_creature = Action::AnnounceCast { card: creature };

    cast(&mut game, narrow, None);
    settle(&mut game);
    game.begin_step(Step::End);
    assert!(game.legal_actions().contains(&cast_sorcery));
    reject(&mut game, cast_creature.clone());

    cast(&mut game, broad, None);
    settle(&mut game);
    assert!(game.legal_actions().contains(&cast_creature));
    reject(&mut game, Action::PlayLand { card: land });
    for viewer in [player, player.other()] {
        let observed = game.observe(viewer).players[player.index()]
            .turn_cast_grants
            .unwrap();
        assert_eq!(observed.flash_until_cleanup, u16::MAX);
        assert_eq!(observed.flash_until_next_turn, 4);
    }

    let first_turn = game.state.turn;
    wait_for(&mut game, |game| {
        game.state.turn > first_turn && game.actor() == Some(player)
    });
    assert_eq!(game.state.active, player.other());
    for _ in 0..3 {
        put(&mut game, player, "Island", Zone::Battlefield);
    }
    assert!(game.legal_actions().contains(&cast_sorcery));
    reject(&mut game, cast_creature);
    let midgame = game.snapshot();
    let mut paid = game.clone();
    act(&mut paid, cast_sorcery);
    assert!(matches!(paid.state.pending, Pending::PayCosts { .. }));
    assert_eq!(game.snapshot(), midgame);
    let opposing_turn = game.state.turn;
    wait_for(&mut game, |game| game.state.turn > opposing_turn);
    assert_eq!(game.state.active, player);
    assert!(!game.cast_timing_granted(player, game.object_ref(sorcery), named("Divination")));

    game.restore(&midgame).unwrap();
    let observed = game.observe(player).players[player.index()]
        .turn_cast_grants
        .unwrap();
    assert_eq!(observed.flash_until_cleanup, 0);
    assert_eq!(observed.flash_until_next_turn, 4);
    assert!(game.cast_timing_granted(player, game.object_ref(sorcery), named("Divination")));
}
