use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const GRAVE_POWER: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::GreatestCreatureCardPowerInGraveyard,
    stats: Stats {
        power: 1,
        toughness: 0,
    },
};
const GRAVE_SCALER: CardRules = CardRules {
    effect: Effect::Creature(0, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, GRAVE_POWER)],
    }],
    extras: &CardExtras {
        scaling_modifiers: &[GRAVE_POWER],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const TAPPED_POWER: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::Not(&StatValue::SourceUntapped),
    stats: Stats {
        power: 1,
        toughness: 0,
    },
};
const POWER_MANA: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, TAPPED_POWER)],
    }],
    extras: &CardExtras {
        scaling_modifiers: &[TAPPED_POWER],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::ChoiceStat {
            colors: 1 << 4,
            amount: &StatValue::ControlledCreaturePowerAtLeast {
                minimum: 4,
                other: false,
            },
        })],
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        targets: TargetPlan::NONE,
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn graveyard_power_uses_all_zone_base_characteristics_and_live_ownership() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GRAVE_SCALER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let ashaya = put(
        &mut game,
        player,
        "Ashaya, Soul of the Wild",
        Zone::Graveyard,
    );
    put(&mut game, player.other(), "Serra Angel", Zone::Graveyard);
    assert_eq!(game.stats(source).power, 0);
    for power in 1..=3 {
        put(&mut game, player, "Forest", Zone::Battlefield);
        assert_eq!(game.stats(ashaya).power, power);
        assert_eq!(game.stats(source).power, power);
    }
    assert_eq!(game.stats(source).toughness, 5);
    let checkpoint = game.snapshot();
    game.move_object(ashaya, Zone::Exile);
    assert_eq!(game.stats(source).power, 0);
    game.restore(&checkpoint).unwrap();
    assert_eq!(game.stats(source).power, 3);
    game.move_object(source, Zone::Graveyard);
    assert_eq!(game.stats(source).power, 0);
}

#[test]
fn mana_counts_actual_post_tap_power_before_the_cast() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &POWER_MANA)]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0; 6];
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    put(&mut game, player.other(), "Serra Angel", Zone::Battlefield);
    assert_eq!(game.stats(source).power, 3);
    let announce = Action::AnnounceCast { card: spell };
    reject(&mut game, announce.clone());
    put(&mut game, player, "Serra Angel", Zone::Battlefield);
    reject(&mut game, announce.clone());
    let actions = game.legal_actions();
    let (index, mana) = actions
        .iter()
        .enumerate()
        .find(|(_, action)| matches!(action, Action::ActivateMana { card, ability: 0, .. } if *card == source))
        .unwrap_or_else(|| panic!("missing mana ability in {actions:?}"));
    let save = game.snapshot();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, mana.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    if game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::ChooseMana { .. }))
    {
        choose(
            &mut game,
            |a| matches!(a, Action::ChooseMana { production } if *production == [0, 0, 0, 0, 2, 0]),
        );
    }
    assert!(game.object_view(source).tapped);
    assert_eq!(game.stats(source).power, 4);
    assert_eq!(game.state.players[player.index()].mana[4], 2);
    act(&mut game, announce);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
    game.restore(&save).unwrap();
    assert!(!game.object_view(source).tapped);
}

#[test]
fn duplicate_name_stat_excludes_lands_tokens_and_opposing_permanents() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let token = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.state.objects[token as usize].copy_kind = CopyKind::Token;
    put(&mut game, player, "Forest", Zone::Battlefield);
    put(&mut game, player, "Forest", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let guard = |g: &Game| {
        g.stat_value(
            StatValue::ControlledNonlandNontokenSharedName,
            g.object_ref(source),
            player,
        )
    };
    assert_eq!(guard(&game), 0);
    game.change_controller(game.object_ref(enemy), player);
    assert_eq!(guard(&game), 1);
    game.phase_out_batch(&[enemy]);
    assert_eq!(guard(&game), 0);
}
