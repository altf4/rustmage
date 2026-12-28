//! Damage observations and attached activation restrictions are independent.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const NONEQUIP: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 0,
        toughness: 0,
    },
    keywords: Keywords::NONE,
};
const TAP_ATTACHMENT: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::SelfEnters,
    targets: TargetPlan::NONE,
    program: &[Instruction::TapAttached],
};
const fn aura_targets(kinds: u8) -> TargetPlan {
    TargetPlan::Single(TargetSpec::one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds,
        relation: -1,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    }))
}
const SLEEP: CardRules = CardRules {
    effect: Effect::Aura(aura_targets(1)),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: NONEQUIP,
    }),
    triggers: &[
        TAP_ATTACHMENT,
        TriggeredAbility {
            condition: TriggerCondition::AttachedCreatureDamaged,
            targets: TargetPlan::NONE,
            program: &[Instruction::SacrificeSource],
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedUntap(
            UntapRestriction::ControllerStep,
        )],
    }],
    ..CardRules::EMPTY
};
const SANCTUM: CardRules = CardRules {
    effect: Effect::Aura(aura_targets(1 | 16)),
    aura: Some(AuraSpec {
        kinds: 1 | 16,
        relation: -1,
        bonus: NONEQUIP,
    }),
    triggers: &[TAP_ATTACHMENT],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::AttachedUntap(UntapRestriction::ControllerStep),
            StaticAbilityFragment::AttachedActivationsProhibited,
        ],
    }],
    ..CardRules::EMPTY
};
const ARCHIVE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Fixed([
            0, 0, 0, 0, 0, 2,
        ]))],
        sorcery: false,
        once_per_turn: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::Any,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

fn shock(game: &mut Game, player: Player, target: CardId) {
    let damage = put(game, player, "Shock", Zone::Hand);
    cast(game, damage, Some(Target::Card(target)));
    settle(game);
}

#[test]
fn only_actual_damage_to_the_attached_creature_sacrifices_the_aura() {
    let sleep = Card::from_name("Sleep Magic").unwrap();
    let _rules = fixture_rules::activate(&[(sleep, &SLEEP)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let victim = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let unrelated = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let aura = spawn(&mut game, player, sleep, Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(victim)));
    settle(&mut game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(victim))
    );
    assert!(game.object_view(victim).tapped);
    game.add_counter(victim, CounterKind::Shield, 1);

    shock(&mut game, player, unrelated);
    assert_eq!(game.object_view(aura).zone, Zone::Battlefield);
    shock(&mut game, player, victim);
    assert_eq!(game.counter_count(victim, CounterKind::Shield), 0);
    assert_eq!(game.object_view(victim).damage, 0);
    assert_eq!(game.object_view(aura).zone, Zone::Battlefield);
    shock(&mut game, player, victim);
    assert_eq!(game.object_view(victim).damage, 2);
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
}

#[test]
fn the_activation_rule_applies_to_actual_and_projected_mana_without_blanking_triggers() {
    let sanctum = Card::from_name("Stuck in Summoner's Sanctum").unwrap();
    let archive = Card::from_name("Hedron Archive").unwrap();
    let _rules = fixture_rules::activate(&[(sanctum, &SANCTUM), (archive, &ARCHIVE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, archive, Zone::Battlefield);
    let aura = spawn(&mut game, player, sanctum, Zone::Hand);
    let boots = put(&mut game, player, "Swiftfoot Boots", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(source)));
    settle(&mut game);
    assert!(game.object_view(source).tapped);
    game.state.objects[source as usize].tapped = false;
    game.state.players[player.index()].mana = [0; 6];
    let produce = Action::ActivateMana {
        card: source,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production: [0, 0, 0, 0, 0, 2],
    };
    let announce = Action::AnnounceCast { card: boots };
    reject(&mut game, produce.clone());
    reject(&mut game, announce.clone());

    let mut released = game.clone();
    released.move_object(aura, Zone::Graveyard);
    act(&mut released, announce);
    act(&mut released, produce);
    pay(&mut released);
    settle(&mut released);
    assert_eq!(released.object_view(boots).zone, Zone::Battlefield);

    game.state.step = Step::Main2;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    settle(&mut game);
    assert_eq!(game.state.step, Step::End);
    assert_eq!(game.state.players[player.index()].life, 21);
    assert_eq!(game.object_view(aura).zone, Zone::Battlefield);
}

#[test]
fn attached_damage_tracks_the_recipient_controller_through_departure() {
    const REFLECT: CardRules = CardRules {
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::AttachedCreatureDamaged,
            targets: TargetPlan::NONE,
            program: &[Instruction::DamagePlayersScaled(
                PlayerSet::EventObjectController,
                AmountValue::DamageReceivedAmount,
            )],
        }],
        static_groups: &[],
        ..SLEEP
    };
    let sleep = Card::from_name("Sleep Magic").unwrap();
    let _rules = fixture_rules::activate(&[(sleep, &REFLECT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let bearer = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let aura = spawn(&mut game, player, sleep, Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(bearer)));
    settle(&mut game);
    let burn = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, burn, Some(Target::Card(bearer)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.object_view(bearer).damage, 2);

    for (controller, leaves) in [(player.other(), false), (player, false), (player, true)] {
        let mut branch = game.clone();
        if controller == player {
            branch.change_controller(branch.object_ref(bearer), player);
        }
        if leaves {
            branch.move_object(bearer, Zone::Graveyard);
        }
        settle(&mut branch);
        assert_eq!(branch.state.players[controller.index()].life, 18);
        assert_eq!(branch.state.players[controller.other().index()].life, 20);
    }
}

#[test]
fn land_tap_triggers_survive_aura_departure_and_bind_the_land_controller() {
    const LAND: CardRules = CardRules {
        effect: Effect::Aura(aura_targets(2)),
        aura: Some(AuraSpec {
            kinds: 2,
            relation: -1,
            bonus: NONEQUIP,
        }),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::AttachedPermanentBecomesTapped,
            targets: TargetPlan::NONE,
            program: &[Instruction::DamageEventObjectController(2)],
        }],
        ..CardRules::EMPTY
    };
    let sleep = Card::from_name("Sleep Magic").unwrap();
    let _rules = fixture_rules::activate(&[(sleep, &LAND)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let land = put(&mut game, p.other(), "Forest", Zone::Battlefield);
    let aura = spawn(&mut game, p, sleep, Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(land)));
    settle(&mut game);
    game.tap_objects_as(p, &[land]);
    assert_eq!(game.state.pending_triggers.len(), 1);
    game.tap_objects_as(p, &[land]);
    assert_eq!(game.state.pending_triggers.len(), 1);
    game.move_object(aura, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 20);
    assert_eq!(game.state.players[p.other().index()].life, 18);
}

#[test]
fn an_aura_moves_before_observing_a_spell_on_its_new_bearer() {
    const MOBILE: CardRules = CardRules {
        effect: Effect::Aura(aura_targets(1)),
        aura: Some(AuraSpec {
            kinds: 1,
            relation: -1,
            bonus: NONEQUIP,
        }),
        activated: &[ActivatedAbility {
            cost: ActivationCost::ZERO,
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            targets: aura_targets(1),
            program: &[Instruction::AttachSourceAura],
        }],
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::AttachedCreatureTargeted { spells_only: true },
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileEventPermanent],
        }],
        ..CardRules::EMPTY
    };
    let sleep = Card::from_name("Sleep Magic").unwrap();
    let _rules = fixture_rules::activate(&[(sleep, &MOBILE)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let old = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let new = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let card = spawn(&mut game, p, sleep, Zone::Hand);
    cast(&mut game, card, Some(Target::Card(old)));
    settle(&mut game);
    act(
        &mut game,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(new),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(
        game.object_view(card).attached_to,
        Some(game.object_ref(new))
    );
    shock(&mut game, p, old);
    assert_eq!(game.object_view(old).damage, 2);
    assert!(game.on_battlefield(card));
    let branch = game.snapshot();
    shock(&mut game, p, new);
    assert_eq!(game.object_view(new).zone, Zone::Exile);
    assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    game.restore(&branch).unwrap();
    let burn = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, burn, Some(Target::Card(new)));
    game.move_object(new, Zone::Exile);
    game.move_object(new, Zone::Battlefield);
    settle(&mut game);
    assert!(game.on_battlefield(new));
    assert_eq!(game.object_view(new).damage, 0);
}

#[test]
fn live_enchant_restriction_is_rechecked_after_a_power_change() {
    const SMALL: CardRules = CardRules {
        extras: &rustmage_core::cards::authored::CardExtras {
            enchant_restriction: Some(EnchantRestriction::PowerAtMost(3)),
            ..rustmage_core::cards::authored::CardExtras::EMPTY
        },
        triggers: &[],
        ..SLEEP
    };
    let sleep = Card::from_name("Sleep Magic").unwrap();
    let _rules = fixture_rules::activate(&[(sleep, &SMALL)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let bearer = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let aura = spawn(&mut game, p, sleep, Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(bearer)));
    settle(&mut game);
    assert!(game.on_battlefield(aura));
    let growth = put(&mut game, p, "Giant Growth", Zone::Hand);
    cast(&mut game, growth, Some(Target::Card(bearer)));
    settle(&mut game);
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
    assert!(game.on_battlefield(bearer));
}
