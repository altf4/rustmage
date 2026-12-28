use crate::support::*;
use rustmage as _;
use rustmage::CardName;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const TAP: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
};
const DISCOUNT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        program: &[Instruction::ReduceNextInstantSorceryCostThisTurn(
            AmountValue::SourcePower,
        )],
        ..TAP
    }],
    ..CardRules::EMPTY
};
const COST: AdditionalCost = AdditionalCost {
    kind: EffectChoiceKind::Sacrifice,
    filter: SacrificeFilter {
        keywords: Keywords::NONE,
        kinds: 1,
        other: false,
        source_only: false,
        nonland: false,
        tokens: None,
        artifact_enchantment_or_token: false,
        subtype: None,
    },
};
const TOKEN_COST: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokensScaled {
            token: Card::DrakeToken,
            amount: AmountValue::SacrificeCostPower,
            tapped: false,
        }],
    ),
    extras: &CardExtras {
        additional_cost: Some(COST),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const PUMP_COST: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            additional: Some(AdditionalCost {
                filter: SacrificeFilter {
                    other: true,
                    ..COST.filter
                },
                ..COST
            }),
            ..ActivationCost::ZERO
        },
        program: &[Instruction::GrowScaled {
            subject: Subject::Source,
            amount: AmountValue::SacrificeCostPower,
            power: 1,
            toughness: 0,
        }],
        ..TAP
    }],
    ..CardRules::EMPTY
};
const TEAM: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::creature_you_control()),
        &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 2,
            },
            Instruction::GrowOtherThanTargetedControlledCreatures {
                power: 1,
                toughness: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};
const FORM: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility {
        program: &[Instruction::SetPermanentGroupBaseStats {
            filters: &[BattlefieldFilter {
                kinds: 1,
                relation: 0,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            exclude_source: true,
            power: Some(ResolvedStatValue::SourcePower),
            toughness: Some(ResolvedStatValue::SourceToughness),
        }],
        ..TAP
    }],
    ..CardRules::EMPTY
};
const NAMED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NonlandCardName),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OpponentCastsChosenName,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::LoseLife(PlayerSet::EventPlayer, 3),
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    }],
    ..CardRules::EMPTY
};
const NAMED_TAP: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[TAP],
    ..CardRules::EMPTY
};

fn activate_tap(g: &mut Game, card: CardId) {
    act(
        g,
        Action::Activate {
            card,
            ability: 0,
            target: None,
            payment: [0; 6],
            counter_payment: Counters::default(),
        },
    );
}
fn pay_sacrifice(g: &mut Game, id: CardId) {
    let object = g.object_ref(id);
    for _ in 0..8 {
        if g.state.announcing.is_none() {
            return;
        }
        match g.state.pending {
            Pending::PayCosts { .. } => pay(g),
            Pending::CastCosts { .. } => {
                let costs = g.observe(g.actor().unwrap()).cast_costs.unwrap();
                let clause = costs.clauses.iter().position(|row| !row.paid).unwrap() as u16;
                act(g, Action::ChooseCastCost { clause });
            }
            Pending::AdditionalCost { .. } => act(g, Action::ChooseAdditionalCost { object }),
            _ => panic!("unexpected sacrifice payment {:?}", g.state.pending),
        }
    }
    panic!("sacrifice cost did not finish");
}

#[test]
fn next_matching_spell_samples_departure_power_and_a_permanent_cast_leaves_it_available() {
    let p = Player::P0;
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &DISCOUNT)]);
    let mut g = scenario(p);
    let source = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    activate_tap(&mut g, source);
    g.add_counter(source, CounterKind::PlusOne, 2);
    g.move_object(source, Zone::Graveyard);
    settle(&mut g);
    let amount = |game: &Game| {
        game.observe(p).players[p.index()]
            .turn_cast_grants
            .map_or(0, |r| r.next_instant_sorcery_generic_reduction)
    };
    assert_eq!(amount(&g), 4);
    let permanent = put(&mut g, p, "Hill Giant", Zone::Hand);
    cast(&mut g, permanent, None);
    settle(&mut g);
    assert_eq!(amount(&g), 4);
    let draw = put(&mut g, p, "Divination", Zone::Hand);
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    act(&mut g, Action::AnnounceCast { card: draw });
    reject(&mut g, Action::PayCosts { payment: [0; 6] });
    assert_eq!(amount(&g), 4);
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 1, 0, 0, 0, 0],
        },
    );
    assert_eq!(amount(&g), 0);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
}

#[test]
fn team_growth_excludes_its_counter_target_and_leaving_source_freezes_both_stats() {
    let p = Player::P0;
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &TEAM),
        (Card::GrizzlyBears, &FORM),
    ]);
    let mut g = scenario(p);
    let source = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let ally = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Opt", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(ally)));
    settle(&mut g);
    assert_eq!(
        (g.object_view(ally).power, g.object_view(ally).toughness),
        (5, 5)
    );
    assert_eq!(
        (g.object_view(source).power, g.object_view(source).toughness),
        (3, 2)
    );
    assert_eq!(g.object_view(foe).power, 3);
    activate_tap(&mut g, source);
    g.add_counter(source, CounterKind::PlusOne, 2);
    g.move_object(source, Zone::Graveyard);
    settle(&mut g);
    // The exact source left as a 5/4. The recipient still has its own two counters.
    assert_eq!(
        (g.object_view(ally).power, g.object_view(ally).toughness),
        (7, 6)
    );
    let late = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    assert_eq!(
        (g.object_view(late).power, g.object_view(late).toughness),
        (3, 3)
    );
}

#[test]
fn powered_costs_use_the_sacrificed_creatures_last_battlefield_value() {
    let p = Player::P0;
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &TOKEN_COST),
        (Card::GrizzlyBears, &PUMP_COST),
    ]);
    let mut g = scenario(p);
    let material = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    g.add_counter(material, CounterKind::PlusOne, 1);
    let source = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let mut token = g.clone();
    let mut negative = g.clone();
    negative.state.objects[material as usize].growth.power = -6;
    assert_eq!(negative.object_view(material).power, -2);
    act(
        &mut negative,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay_sacrifice(&mut negative, material);
    settle(&mut negative);
    assert_eq!(negative.object_view(source).power, 0);
    let spell = put(&mut token, p, "Opt", Zone::Hand);
    act(&mut token, Action::AnnounceCast { card: spell });
    pay_sacrifice(&mut token, material);
    assert_eq!(token.object_view(material).zone, Zone::Graveyard);
    settle(&mut token);
    assert_eq!(
        token
            .state
            .objects
            .iter()
            .filter(|o| o.zone == Zone::Battlefield && o.is_token())
            .count(),
        4
    );
    act(
        &mut g,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay_sacrifice(&mut g, material);
    settle(&mut g);
    assert_eq!(
        (g.object_view(source).power, g.object_view(source).toughness),
        (6, 2)
    );
}

#[test]
fn naming_an_opponents_card_triggers_on_its_cast_and_ignores_its_activation() {
    let p = Player::P0;
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &NAMED),
        (Card::from_name("Short Bow").unwrap(), &NAMED_TAP),
    ]);
    let mut g = scenario(p);
    let keeper = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    cast(&mut g, keeper, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(
        &mut g,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CardName(CardName::from_name("Short Bow").unwrap()),
        },
    );
    settle(&mut g);
    let other = p.other();
    let tapper = put(&mut g, other, "Short Bow", Zone::Battlefield);
    act(&mut g, Action::Pass);
    activate_tap(&mut g, tapper);
    settle(&mut g);
    assert_eq!(g.state.players[other.index()].life, 20);
    g.state.active = other;
    g.state.priority = other;
    let artifact = put(&mut g, other, "Short Bow", Zone::Hand);
    cast(&mut g, artifact, None);
    settle(&mut g);
    assert_eq!(g.state.players[other.index()].life, 17);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
}

const FILTERED_GRANT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GrantControlledSubtypeCreatureActivationUntilEndOfTurn {
                subtype: "Bear",
                ability: 0,
            },
        ],
    ),
    extras: &CardExtras {
        self_granted_activation_templates: &[0],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        program: &[Instruction::DamagePlayers(PlayerSet::Opponent, 1)],
        ..TAP
    }],
    ..CardRules::EMPTY
};
const EXILE_GRANT: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::GrantTargetSelfAbilityUntilEndOfTurn(
            SelfGrantedAbilityKind::ExileOnLeavingBattlefield,
        )],
    ),
    ..CardRules::EMPTY
};

#[test]
fn temporary_abilities_freeze_the_controlled_subtype_and_replace_only_the_exact_target_departure() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &FILTERED_GRANT),
        (Card::from_name("Abrade").unwrap(), &EXILE_GRANT),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let giant = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut g, p, "Opt", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    let late = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let recipients: Vec<_> = g
        .observe(p)
        .self_granted_abilities
        .unwrap()
        .into_iter()
        .map(|r| r.recipient.card)
        .collect();
    assert_eq!(recipients, vec![bear]);
    let granted = |game: &Game, card| {
        game.legal_actions().into_iter().find(|action| matches!(action,Action::AnnounceSelfGrantedAbility{source,..} if source.card==card))
    };
    let activation = granted(&g, bear).unwrap();
    assert!(
        [giant, foe, late]
            .iter()
            .all(|&id| granted(&g, id).is_none())
    );
    let mut sick = g.clone();
    sick.state.objects[bear as usize].summoning_sick = true;
    assert!(granted(&sick, bear).is_none());
    act(&mut g, activation);
    pay(&mut g);
    settle(&mut g);
    assert!(g.object_view(bear).tapped);
    assert_eq!(g.state.players[p.other().index()].life, 19);
    let mark = put(&mut g, p, "Abrade", Zone::Hand);
    cast(&mut g, mark, Some(Target::Card(giant)));
    settle(&mut g);
    let mut ordinary = g.clone();
    let bounce = put(&mut ordinary, p, "Unsummon", Zone::Hand);
    cast(&mut ordinary, bounce, Some(Target::Card(bear)));
    settle(&mut ordinary);
    assert_eq!(ordinary.object_view(bear).zone, Zone::Hand);
    let bounce = put(&mut g, p, "Unsummon", Zone::Hand);
    cast(&mut g, bounce, Some(Target::Card(giant)));
    settle(&mut g);
    assert_eq!(g.object_view(giant).zone, Zone::Exile);
}
