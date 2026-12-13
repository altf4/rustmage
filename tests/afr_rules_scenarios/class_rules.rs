use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const SPELL_DAMAGE: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CastSpellDamagePlayersScaled(
            PlayerSet::Opponent,
            AmountValue::Stat(StatValue::InstantSorcerySpellsCastThisTurn),
        )],
    }],
    ..CardRules::EMPTY
};
const QUIET_SPELL: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    ..CardRules::EMPTY
};

#[test]
fn triggering_spells_deal_their_own_damage_at_resolution_and_keep_departure_keywords() {
    let class = Card::from_name("Blacksmith's Talent").unwrap();
    let _fixture = fixture_rules::activate(&[
        (class, &SPELL_DAMAGE),
        (Card::Shock, &QUIET_SPELL),
        (Card::from_name("Opt").unwrap(), &QUIET_SPELL),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut g = scenario(player);
        let source = spawn(&mut g, player, class, Zone::Battlefield);
        let first = put(&mut g, player, "Shock", Zone::Hand);
        let second = put(&mut g, player, "Opt", Zone::Hand);
        cast(&mut g, first, None);
        let first_ref = g.object_ref(first);
        cast(&mut g, second, None);
        let second_ref = g.object_ref(second);
        let lifelink = put(
            &mut g,
            player,
            "Heartflame Duelist // Heartflame Slash",
            Zone::Battlefield,
        );
        let id = g
            .state
            .stack
            .iter()
            .find(|spell| {
                spell.kind == StackKind::Spell
                    && spell.source.is_some_and(|s| s.object == second_ref)
            })
            .unwrap()
            .id;
        assert!(g.counter_stack_item(id, false));
        g.move_object(lifelink, Zone::Graveyard);
        g.move_object(source, Zone::Graveyard);
        settle(&mut g);
        let damage = g.damage_turn_facts(player);
        assert_eq!(damage.sources, [first_ref, second_ref]);
        assert_eq!(*damage.dealt_by_color, [0, 2, 0, 2, 0]);
        assert_eq!(g.state.players[player.other().index()].life, 16);
        assert_eq!(g.state.players[player.index()].life, 22);
    }
}
const LEVEL: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::ClassLevelExactly(1),
    sorcery: true,
    targets: TargetPlan::NONE,
    cost: ActivationCost {
        colored: BLUE,
        mana_component: true,
        ..ActivationCost::ZERO
    },
    program: &[Instruction::GainClassLevel(2)],
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};
const CLASS: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        LEVEL,
        ActivatedAbility {
            guard: ActivationGuard::Always,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
            ..LEVEL
        },
    ],
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::LookAtLibraryTopIf(
                StatValue::SourceClassLevelAtLeast(2),
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::EquipActivationReductionIf {
                amount: 2,
                condition: StatValue::SourceClassLevelAtLeast(2),
            }],
        },
    ],
    ..CardRules::EMPTY
};
const MANA_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        sorcery: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed(BLUE),
            quality: &ManaQuality {
                restriction: ManaRestriction::InstantSorceryOrClassLevel,
                spell_bonus: ManaSpellBonus::None,
                retention: ManaRetention::Step,
            },
        })],
        ..LEVEL
    }],
    ..CardRules::EMPTY
};
const TAX: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentSpellTaxDuringOwnTurn(1)],
    }],
    ..CardRules::EMPTY
};

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

#[test]
fn level_mana_qualifies_by_the_activated_ability_and_gates_private_look_and_equip() {
    let class = Card::from_name("Blacksmith's Talent").unwrap();
    let _fixture =
        fixture_rules::activate(&[(class, &CLASS), (Card::GrizzlyBears, &MANA_CREATURE)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, class, Zone::Battlefield);
        let mana = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let equipment = put(&mut game, player, "Hexgold Halberd", Zone::Battlefield);
        let top = put(&mut game, player, "Island", Zone::Library);
        let opt = put(&mut game, player, "Opt", Zone::Hand);
        let creature = put(&mut game, player, "Spectral Sailor", Zone::Hand);
        let look = |g: &Game, viewer| {
            g.observe(viewer).known_library_top[player.index()]
                .as_ref()
                .map(|card| card.object)
        };
        assert_eq!(look(&game, player), None);

        let mut before = game.clone();
        act(&mut before, activate(equipment, 0));
        act(
            &mut before,
            Action::ChooseTarget {
                target: Target::Card(mana),
            },
        );
        assert_eq!(before.mana_payment_domain().unwrap().generic, 2);

        game.state.players[player.index()].mana = [0; 6];
        let tap = Action::ActivateMana {
            card: mana,
            ability: 0,
            production: BLUE,
            payment: [0; 6],
            counter_payment: Counters::default(),
        };
        for floated in [false, true] {
            let mut branch = game.clone();
            if floated {
                act(&mut branch, tap.clone());
            }
            assert!(
                branch
                    .legal_actions()
                    .contains(&Action::AnnounceCast { card: opt })
            );
            reject(&mut branch, Action::AnnounceCast { card: creature });
            reject(&mut branch, activate(source, 1));
            act(&mut branch, activate(source, 0));
            if !floated {
                act(&mut branch, tap.clone());
            }
            pay(&mut branch);
            assert_eq!(look(&branch, player), None);
            settle(&mut branch);
            assert_eq!(look(&branch, player), Some(branch.object_ref(top)));
            assert_eq!(look(&branch, player.other()), None);
            // The generic reduction cannot pay the red requirement.
            reject(&mut branch, activate(equipment, 0));
            branch.state.players[player.index()].mana[3] = 1;
            act(&mut branch, activate(equipment, 0));
            act(
                &mut branch,
                Action::ChooseTarget {
                    target: Target::Card(mana),
                },
            );
            assert_eq!(branch.mana_payment_domain().unwrap().generic, 0);
            pay(&mut branch);
            settle(&mut branch);
            assert_eq!(
                branch.object_view(equipment).attached_to,
                Some(branch.object_ref(mana))
            );
            branch.move_object(source, Zone::Exile);
            assert_eq!(look(&branch, player), None);
        }
    }
}

#[test]
fn active_player_tax_affects_opposing_creatures_as_well_as_other_spells() {
    let printed = Card::from_name("Blacksmith's Talent").unwrap();
    let _fixture = fixture_rules::activate(&[(printed, &TAX)]);
    for active in [Player::P0, Player::P1] {
        let mut root = scenario(active);
        spawn(&mut root, active, printed, Zone::Battlefield);
        spawn(&mut root, active, printed, Zone::Battlefield);
        spawn(&mut root, active.other(), printed, Zone::Battlefield);
        for (caster, tax) in [(active, 0), (active.other(), 2)] {
            for (name, base_generic) in [("Opt", 0), ("Spectral Sailor", 0)] {
                let mut game = root.clone();
                let spell = put(&mut game, caster, name, Zone::Hand);
                game.state.priority = caster;
                act(&mut game, Action::AnnounceCast { card: spell });
                assert_eq!(
                    game.mana_payment_domain().unwrap().generic,
                    base_generic + tax
                );
                pay(&mut game);
                assert_eq!(game.state.stack.last().unwrap().controller, caster);
            }
        }
    }
}

const BARDS: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::ControlledLegendaryCreatureEntryCounter(CounterKind::PlusOne),
        ],
    }],
    ..CardRules::EMPTY
};
const SMITH: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ControlledCreatureRecipientScaling {
            value: StatValue::SourceEquipmentCount,
            stats: Stats {
                power: 2,
                toughness: 0,
            },
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn prospective_legendary_status_controls_entry_counters_on_token_copies() {
    let class = Card::from_name("Blacksmith's Talent").unwrap();
    let _fixture = fixture_rules::activate(&[(class, &BARDS)]);
    let owner = Player::P1;
    let mut game = scenario(owner);
    spawn(&mut game, owner, class, Zone::Battlefield);
    spawn(&mut game, owner, class, Zone::Battlefield);
    spawn(&mut game, owner.other(), class, Zone::Battlefield);
    for (controller, legendary, expected) in [
        (owner, true, 2),
        (owner, false, 0),
        (owner.other(), true, 1),
    ] {
        let token = game.state.objects.len() as CardId;
        game.stage_copy_creation(
            controller,
            CopyRecipe {
                overrides: Some(CopyOverrides {
                    legendary: Some(legendary),
                    ..CopyOverrides::NONE
                }),
                ..CopyRecipe::new(Card::GrizzlyBears)
            },
            1,
        );
        assert!(!game.advance_entries());
        let view = game.object_view(token);
        assert_eq!(view.is_legendary(), legendary);
        assert_eq!(view.counters.get(CounterKind::PlusOne), expected);
        assert_eq!(
            stats(&game, token),
            (2 + i128::from(expected), 2 + i128::from(expected))
        );
    }
}

#[test]
fn each_recipient_counts_its_own_equipment_regardless_of_who_owns_it() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &SMITH)]);
    let owner = Player::P0;
    let mut game = scenario(owner);
    let smith = put(&mut game, owner, "Grizzly Bears", Zone::Battlefield);
    let recipient = put(&mut game, owner, "Bear Cub", Zone::Battlefield);
    let opponent = put(&mut game, owner.other(), "Bear Cub", Zone::Battlefield);
    let boots = put(&mut game, owner, "Swiftfoot Boots", Zone::Battlefield);
    let foreign_boots = put(
        &mut game,
        owner.other(),
        "Swiftfoot Boots",
        Zone::Battlefield,
    );
    for equipment in [boots, foreign_boots] {
        game.state.objects[equipment as usize].attached_to = Some(game.object_ref(recipient));
    }
    assert_eq!(stats(&game, recipient), (6, 2));
    assert_eq!(stats(&game, smith), (2, 2));
    game.state.objects[foreign_boots as usize].attached_to = Some(game.object_ref(opponent));
    assert_eq!(stats(&game, opponent), (2, 2));
    assert_eq!(stats(&game, recipient), (4, 2));
    act(&mut game, activate(boots, 0));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(smith),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, recipient), (2, 2));
    assert_eq!(stats(&game, smith), (4, 2));
    game.move_object(boots, Zone::Exile);
    assert_eq!(stats(&game, smith), (2, 2));
}

const LEGENDARY_DISCOUNT: SpellReduction = SpellReduction {
    filter: CastFilter::Legendary,
    source_only: false,
    turn: CostTurn::Any,
    guard: StepGuard::ClassLevelAtLeast(2),
    amount: SpellReductionAmount::MatchingColors([0, 0, 0, 1, 1]),
};
const MATCHING: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, LEGENDARY_DISCOUNT)],
    }],
    extras: &CardExtras {
        cost_reductions: &[LEGENDARY_DISCOUNT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const fn ordinary(color: ChoiceColor) -> SpellReduction {
    SpellReduction {
        guard: StepGuard::Always,
        amount: SpellReductionAmount::ColoredStat {
            color,
            value: StatValue::Fixed(1),
            factor: 1,
        },
        ..LEGENDARY_DISCOUNT
    }
}
const ORDINARY_COLORS: &[SpellReduction] =
    &[ordinary(ChoiceColor::Red), ordinary(ChoiceColor::Green)];
const ORDINARY: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CostReduction(0, ORDINARY_COLORS[0]),
            StaticAbilityFragment::CostReduction(1, ORDINARY_COLORS[1]),
        ],
    }],
    extras: &CardExtras {
        cost_reductions: ORDINARY_COLORS,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn matching_color_reductions_stack_and_only_reduce_printed_colored_requirements() {
    let class = Card::from_name("Blacksmith's Talent").unwrap();
    let _fixture = fixture_rules::activate(&[(class, &MATCHING)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let first = spawn(&mut game, p, class, Zone::Battlefield);
    let second = spawn(&mut game, p, class, Zone::Battlefield);
    let gwenna = put(&mut game, p, "Gwenna, Eyes of Gaea", Zone::Hand);
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut game, Action::AnnounceCast { card: gwenna });
    for id in [first, second] {
        game.state.objects[id as usize].class_level = 2;
    }
    reject(&mut game, Action::AnnounceCast { card: bear });
    let mut short = game.clone();
    short.state.players[p.index()].mana[5] = 1;
    reject(&mut short, Action::AnnounceCast { card: gwenna });
    act(&mut game, Action::AnnounceCast { card: gwenna });
    assert_eq!(game.mana_payment_domain().unwrap().generic, 2);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(gwenna).zone, Zone::Battlefield);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
}

#[test]
fn a_multiple_color_reduction_is_one_effect_in_the_casters_chosen_order() {
    let class = Card::from_name("Blacksmith's Talent").unwrap();
    let ordinary = Card::from_name("Phyrexian Arena").unwrap();
    let _fixture = fixture_rules::activate(&[(class, &MATCHING), (ordinary, &ORDINARY)]);
    let owner = Player::P1;
    let mut game = scenario(owner);
    let source = spawn(&mut game, owner, class, Zone::Battlefield);
    game.state.objects[source as usize].class_level = 2;
    spawn(&mut game, owner, ordinary, Zone::Battlefield);
    let spell = put(&mut game, owner, "Radha, Coalition Warlord", Zone::Hand);
    game.state.players[owner.index()].mana = [0, 0, 0, 0, 0, 2];
    let mut short = game.clone();
    short.state.players[owner.index()].mana[5] = 1;
    act(&mut short, Action::AnnounceCast { card: spell });
    assert_eq!(short.mana_payment_domain().unwrap().generic, 0);
    act(&mut game, Action::AnnounceCast { card: spell });
    assert_eq!(
        game.observe(owner)
            .spell_reduction_choices
            .iter()
            .map(|cost| cost.generic)
            .collect::<Vec<_>>(),
        [0, 2]
    );
    assert!(
        game.observe(owner.other())
            .spell_reduction_choices
            .is_empty()
    );
    reject(&mut game, Action::ChooseSpellReductionOrder { generic: 1 });
    let checkpoint = game.snapshot();
    for payable in [0, 2] {
        game.restore(&checkpoint).unwrap();
        let action = Action::ChooseSpellReductionOrder { generic: payable };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(owner, indexed.revision(), index)
            .unwrap();
        act(&mut game, action);
        assert_eq!(indexed.snapshot(), game.snapshot());
        assert_eq!(game.mana_payment_domain().unwrap().generic, payable);
        pay(&mut game);
        assert_eq!(game.state.players[owner.index()].mana[5], 2 - payable);
    }
}
