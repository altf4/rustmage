use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const SECOND_CAST: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersIfCastOrdinal(2),
        targets: one(TargetRule::Creature),
        program: &[Instruction::PutCounters {
            subject: Subject::Targets,
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    }],
    ..CardRules::EMPTY
};

const ENTERING_TOUGHNESS: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherFilteredEntersYou(EntryPredicate::SubtypeAny(&[
            "Angel", "Cleric",
        ])),
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::EnteringCreatureToughness,
        )],
    }],
    ..CardRules::EMPTY
};

const DEATH_POWER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDiesWithPowerAtLeast(3),
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

const VEHICLE_TOUGHNESS: CardRules = CardRules {
    effect: Effect::Creature(0, 6),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::CrewVehiclesWithToughness],
    }],
    ..CardRules::EMPTY
};

const BLOCK_WITH_COMPANY: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CantBlockAlone],
    }],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn a_block_only_company_rule_allows_solo_attacks_and_two_restricted_blockers() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &BLOCK_WITH_COMPANY)]);
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut game, defender, "Hill Giant", Zone::Battlefield);
    game.begin_step(Step::BeginCombat);
    pass_pair(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    let block = |blocker| Action::Block { blocker, attacker };
    reject(&mut game, block(blocker));
    let second = put(&mut game, defender, "Hill Giant", Zone::Battlefield);
    act(&mut game, block(blocker));
    reject(&mut game, Action::FinishBlockers);
    act(&mut game, block(second));
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.state.blocks, [(blocker, attacker), (second, attacker)]);
    game.move_object(second, Zone::Exile);
    assert_eq!(game.state.blocks, [(blocker, attacker)]);
}

#[test]
fn nontoken_death_history_counts_both_seats_and_ignores_tokens_and_exile_replacements() {
    let player = Player::P0;
    let mut game = scenario(player);
    let friendly = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let opposing = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    game.create_tokens(player, Card::from_catalogue_id(5324), 1, false);
    let token = (0..game.state.objects.len())
        .map(|id| id as CardId)
        .find(|&id| game.object_view(id).is_token())
        .unwrap();
    let deaths = game.move_objects_raw(&[friendly, opposing, token], Zone::Graveyard);
    game.finish_zone_events(&deaths, &[]);
    assert_eq!(game.observe(player).creatures_died_this_turn, 3);
    assert_eq!(game.observe(player).nontoken_creatures_died_this_turn, 2);

    put(&mut game, player, "Rest in Peace", Zone::Battlefield);
    let replaced = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    game.move_object(replaced, Zone::Graveyard);
    assert_eq!(game.object_view(replaced).zone, Zone::Exile);
    assert_eq!(game.observe(player).nontoken_creatures_died_this_turn, 2);
    game.begin_step(Step::End);
    pass_pair(&mut game);
    assert_eq!(game.observe(player).nontoken_creatures_died_this_turn, 0);
}

const OWN_HAND_BOUNCER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersIfCastFromOwnHand,
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnNonlandsWithoutSubtypes(&[
            "Giant", "Wizard",
        ])],
    }],
    ..CardRules::EMPTY
};

const ACTIVATION_LOCK: CardRules = CardRules {
    effect: Effect::Spell(
        one(rustmage_core::cards::authored::object(0)),
        &[
            Instruction::Tap,
            Instruction::PreventTargetActivationsUntilCleanup,
        ],
    ),
    ..CardRules::EMPTY
};

const GHOSTFORM_GRANT: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::Ghostform,
                amount: 1,
            },
            Instruction::GrantTargetPermanentTrigger(0),
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::BattlefieldDeparture(
            DepartureRule {
                subject: DepartureSubject::SelfOnly,
                destinations: &[Zone::Graveyard, Zone::Exile],
                ..DepartureRule::ANY
            },
        )),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ReturnEventCardToHand,
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn repeated_departure_grants_outlive_their_markers_and_each_trigger_independently() {
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &GHOSTFORM_GRANT)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let victim = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    for _ in 0..2 {
        let grant = put(&mut game, player, spell.name(), Zone::Hand);
        cast(&mut game, grant, Some(Target::Card(victim)));
        settle(&mut game);
    }
    assert_eq!(game.counter_count(victim, CounterKind::Ghostform), 2);
    game.pay_counters(victim, &Counters::of(CounterKind::Ghostform, 2));
    let mut bounced = game.clone();
    assert!(bounced.move_object(victim, Zone::Hand).moved);
    act(&mut bounced, Action::Pass);
    settle(&mut bounced);
    assert_eq!(bounced.state.players[opponent.index()].life, 20);

    for destination in [Zone::Graveyard, Zone::Exile] {
        let mut branch = game.clone();
        assert!(branch.move_object(victim, destination).moved);
        for _ in 0..8 {
            if branch.state.players[opponent.index()].life == 22 {
                break;
            }
            choose(&mut branch, |action| {
                matches!(action, Action::Pass | Action::PutTrigger { .. })
            });
        }
        assert_eq!(branch.state.players[opponent.index()].life, 22);
        assert_eq!(branch.object_view(victim).zone, Zone::Hand);
        assert_eq!(branch.state.players[player.index()].life, 20);
    }
}

#[test]
fn exact_cleanup_activation_lock_survives_untapping_and_blocks_projected_mana() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &ACTIVATION_LOCK)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let spell = put(&mut game, player, "Shock", Zone::Hand);
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 1];
    let bear_cast = Action::AnnounceCast { card: bear };
    assert!(game.legal_actions().contains(&bear_cast));
    cast(&mut game, spell, Some(Target::Card(land)));
    settle(&mut game);
    assert!(game.object_view(land).tapped);
    game.untap_objects(&[land], untap_rules::UntapCause::Effect);
    let tap = Action::TapMana { card: land };
    reject(&mut game, tap.clone());
    reject(&mut game, bear_cast);
    let mut blinked = game.clone();
    assert!(blinked.move_object(land, Zone::Exile).moved);
    assert!(blinked.move_object(land, Zone::Battlefield).moved);
    assert!(blinked.legal_actions().contains(&tap));
    game.begin_step(Step::End);
    pass_pair(&mut game);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(player));
    assert!(game.legal_actions().contains(&tap));
}

#[test]
fn only_the_own_hand_cast_bounces_nonlands_without_either_live_subtype() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &OWN_HAND_BOUNCER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Hand);
    let entrant = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let artifact = put(&mut game, opponent, "Goldvein Pick", Zone::Battlefield);
    let walker = put(
        &mut game,
        opponent,
        "Kaito, Bane of Nightmares",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 3);
    let wizard = put(&mut game, opponent, "Aether Channeler", Zone::Battlefield);
    let land = put(&mut game, opponent, "Island", Zone::Battlefield);
    let stolen = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    game.record_control(game.object_ref(stolen), player, None);
    assert!(game.move_object(entrant, Zone::Battlefield).moved);
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Battlefield);

    cast(&mut game, source, None);
    settle(&mut game);
    for kept in [source, entrant, land, wizard] {
        assert_eq!(game.object_view(kept).zone, Zone::Battlefield);
    }
    for returned in [artifact, walker, stolen] {
        assert_eq!(game.object_view(returned).zone, Zone::Hand);
        assert_eq!(game.object_view(returned).owner, opponent);
    }
}

const BINDING_AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedUntap(
            UntapRestriction::ControllerStep,
        )],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::TapAttached,
            Instruction::AttachedCreaturePowerDamagePlayers(PlayerSet::Controller),
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn an_aura_entry_can_make_its_enchanted_creature_damage_the_auras_controller_after_departure() {
    let aura = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &BINDING_AURA)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let bearer = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let binding = put(&mut game, player, aura.name(), Zone::Hand);
    let growth = put(&mut game, player, "Giant Growth", Zone::Hand);
    cast(&mut game, binding, Some(Target::Card(bearer)));
    pass_pair(&mut game);
    cast(&mut game, growth, Some(Target::Card(bearer)));
    pass_pair(&mut game);
    let mut departed = game.clone();
    assert!(departed.move_object(binding, Zone::Graveyard).moved);
    assert!(departed.move_object(bearer, Zone::Graveyard).moved);
    settle(&mut departed);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 15);
    assert_eq!(departed.state.players[player.index()].life, 15);
    assert!(game.object_view(bearer).tapped);
    assert_eq!(game.state.players[player.other().index()].life, 20);
}

#[test]
fn second_cast_entry_uses_the_exact_spells_ordinal_after_a_third_cast() {
    let card = Card::from_name("Savannah Lions").unwrap();
    let _rules = fixture_rules::activate(&[(card, &SECOND_CAST)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let first = put(&mut game, player, "Shock", Zone::Hand);
    let second = put(&mut game, player, card.name(), Zone::Hand);
    let third = put(&mut game, player, "Shock", Zone::Hand);
    let recipient = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, first, Some(Target::Player(player.other())));
    settle(&mut game);
    cast(&mut game, second, None);
    cast(&mut game, third, Some(Target::Player(player.other())));
    assert_eq!(game.state.players[player.index()].spells_cast_this_turn, 3);
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );
    settle(&mut game);
    assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 1);

    assert!(game.move_object(second, Zone::Hand).moved);
    assert!(game.move_object(second, Zone::Battlefield).moved);
    settle(&mut game);
    assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 1);
}

#[test]
fn an_entry_life_trigger_reads_both_live_toughness_and_latest_departure_toughness() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &ENTERING_TOUGHNESS)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let entrant = put(&mut game, player, "Youthful Valkyrie", Zone::Hand);
    let growth = put(&mut game, player, "Giant Growth", Zone::Hand);
    cast(&mut game, entrant, None);
    pass_pair(&mut game);
    cast(&mut game, growth, Some(Target::Card(entrant)));
    pass_pair(&mut game);
    let expected = i128::from(20) + game.stats(entrant).toughness;
    let mut departed = game.clone();
    assert!(departed.move_object(entrant, Zone::Graveyard).moved);
    assert!(departed.move_object(entrant, Zone::Battlefield).moved);
    settle(&mut game);
    settle(&mut departed);
    assert_eq!(game.state.players[player.index()].life, expected);
    assert_eq!(departed.state.players[player.index()].life, expected + 3);
}

#[test]
fn dying_creature_checks_signed_power_before_it_queues_a_trigger() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &DEATH_POWER)]);
    let player = Player::P0;
    for power_bonus in [0, 1] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        game.state.objects[source as usize].growth.power = power_bonus;
        let lethal = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, lethal, Some(Target::Card(source)));
        pass_pair(&mut game);
        assert_eq!(game.state.stack.len(), power_bonus as usize);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 20 + power_bonus);
    }
}

#[test]
fn the_toughness_contributor_can_crew_a_vehicle_and_cannot_saddle_a_mount() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &VEHICLE_TOUGHNESS)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let contributor = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let vehicle = put(&mut game, player, "Mobile Homestead", Zone::Battlefield);
    let mount = put(&mut game, player, "Giant Beaver", Zone::Battlefield);
    let cost = |card| Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, cost(mount));
    act(&mut game, cost(vehicle));
    let object = game.object_ref(contributor);
    act(&mut game, Action::ChooseCrewer { object });
    act(&mut game, Action::FinishCrew);
    settle(&mut game);
    assert!(game.object_view(contributor).tapped);
    assert!(game.object_view(vehicle).is_creature());
}
