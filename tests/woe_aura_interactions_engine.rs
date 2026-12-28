//! Grouped Aura targets, exact attached sacrifice payments and live attachment scaling.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const OPPONENT_CREATURE: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 1,
    relation: 1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const TAKEDOWN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec {
                rule: TargetRule::Filtered {
                    base: &TargetRule::creature_you_control(),
                    predicate: &TargetPredicate::Enchanted,
                },
                min: 0,
                max: usize::MAX,
            },
            TargetSpec {
                rule: TargetRule::Grouped {
                    base: &TargetRule::creature_you_control(),
                    constraint: TargetGroupConstraint::OtherThanGroup(0),
                },
                min: 0,
                max: 1,
            },
            TargetSpec::one(OPPONENT_CREATURE),
        ]),
        &[Instruction::GroupsPowerDamage {
            sources: &[0, 1],
            recipient: 2,
        }],
    ),
    ..CardRules::EMPTY
};
const TROLL: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificeAttachedPermanent,
                filter: SacrificeFilter {
                    kinds: 32,
                    subtype: Some("Aura"),
                    keywords: Keywords::NONE,
                    source_only: false,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(OPPONENT_CREATURE)),
        program: &[Instruction::ExileIfDiesThisTurn, Instruction::FightSource],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
const LEADER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupScaling {
            filters: &[CreatureFilter {
                relation: 0,
                other: true,
                subtype: None,
                keyword: Keywords::NONE,
                attacking: false,
                tokens: None,
                artifact: false,
            }],
            value: StatValue::SourceAuraOrEquipmentCount,
            stats: Stats {
                power: 1,
                toughness: 0,
            },
        }],
    }],
    ..CardRules::EMPTY
};

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}
fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}
fn cast_aura(g: &mut Game, player: Player, recipient: CardId) -> CardId {
    let aura = put(g, player, "Bestial Bloodline", Zone::Hand);
    cast(g, aura, Some(Target::Card(recipient)));
    settle(g);
    assert_eq!(
        g.object_view(aura).attached_to,
        Some(g.object_ref(recipient))
    );
    aura
}

#[test]
fn two_friendly_target_groups_share_one_damage_batch_and_are_revalidated() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &TAKEDOWN)]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut g = scenario(player);
        let first = put(&mut g, player, "Hill Giant", Zone::Battlefield);
        let second = put(&mut g, player, "Bear Cub", Zone::Battlefield);
        let third = put(&mut g, player, "Bear Cub", Zone::Battlefield);
        let opponent = put(&mut g, other, "Hill Giant", Zone::Battlefield);
        g.state.objects[opponent as usize].growth.toughness = 15;
        let aura = cast_aura(&mut g, player, first);
        cast_aura(&mut g, player, second);
        let spell = put(&mut g, player, "Divination", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: spell });
        reject(&mut g, target(third));
        act(&mut g, target(first));
        act(&mut g, target(second));
        act(&mut g, Action::FinishTargets);
        reject(&mut g, target(first));
        act(&mut g, target(third));
        act(&mut g, target(opponent));
        pay(&mut g);

        let mut shielded = g.clone();
        shielded.add_counter(opponent, CounterKind::Shield, 1);
        settle(&mut shielded);
        assert_eq!(shielded.object_view(opponent).damage, 0);
        assert_eq!(shielded.counter_count(opponent, CounterKind::Shield), 0);

        let mut partial = g.clone();
        act(&mut partial, Action::Pass);
        let disenchant = put(&mut partial, other, "Disenchant", Zone::Hand);
        cast(&mut partial, disenchant, Some(Target::Card(aura)));
        settle(&mut partial);
        assert_eq!(partial.object_view(first).power, 3);
        assert_eq!(partial.object_view(opponent).damage, 6);

        let mut missing = g.clone();
        act(&mut missing, Action::Pass);
        let bounce = put(&mut missing, other, "Unsummon", Zone::Hand);
        cast(&mut missing, bounce, Some(Target::Card(opponent)));
        settle(&mut missing);
        assert_eq!(missing.object_view(opponent).zone, Zone::Hand);
        assert_eq!(missing.object_view(first).damage, 0);

        settle(&mut g);
        assert_eq!(g.object_view(opponent).damage, 11);
    }
}

#[test]
fn an_attached_sacrifice_requires_the_payers_aura_on_the_exact_source() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &TROLL)]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut g = scenario(player);
        let source = put(&mut g, player, "Hill Giant", Zone::Battlefield);
        let friend = put(&mut g, player, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut g, other, "Bear Cub", Zone::Battlefield);
        let wrong_attachment = cast_aura(&mut g, player, friend);
        g.state.active = other;
        g.state.priority = other;
        let wrong_controller = cast_aura(&mut g, other, source);
        g.state.active = player;
        g.state.priority = player;
        reject(&mut g, activate(source));
        let payable = cast_aura(&mut g, player, source);
        assert_eq!(g.object_view(source).power, 8);
        act(&mut g, activate(source));
        act(&mut g, target(enemy));
        for object in [wrong_attachment, wrong_controller].map(|id| g.object_ref(id)) {
            reject(&mut g, Action::ChooseAdditionalCost { object });
        }
        let object = g.object_ref(payable);
        act(&mut g, Action::ChooseAdditionalCost { object });
        pay(&mut g);
        assert_eq!(g.object_view(payable).zone, Zone::Graveyard);
        assert_eq!(g.object_view(source).power, 6);
        settle(&mut g);
        assert_eq!(g.object_view(enemy).zone, Zone::Exile);
        assert_eq!(g.object_view(source).damage, 2);
        assert_eq!(g.object_view(wrong_attachment).zone, Zone::Battlefield);
        assert_eq!(g.object_view(wrong_controller).zone, Zone::Battlefield);
    }
}

#[test]
fn aura_and_equipment_count_for_other_controlled_creatures_independent_of_attachment_owner() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &LEADER)]);
    let player = Player::P0;
    let mut g = scenario(player);
    let leader = put(&mut g, player, "Hill Giant", Zone::Battlefield);
    let friend = put(&mut g, player, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, player.other(), "Bear Cub", Zone::Battlefield);
    let bow = put(&mut g, player, "Short Bow", Zone::Battlefield);
    act(&mut g, activate(bow));
    act(&mut g, target(leader));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(friend).power, 3);

    g.state.active = player.other();
    g.state.priority = player.other();
    let aura = cast_aura(&mut g, player.other(), leader);
    assert_eq!(g.object_view(leader).power, 5);
    assert_eq!(g.object_view(friend).power, 4);
    assert_eq!(g.object_view(friend).toughness, 2);
    assert_eq!(g.object_view(foe).power, 2);

    let removal = put(&mut g, player.other(), "Disenchant", Zone::Hand);
    cast(&mut g, removal, Some(Target::Card(aura)));
    settle(&mut g);
    assert_eq!(g.object_view(friend).power, 3);
}

const LEGENDARY_CREATURE_AURA: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
        base: &TargetRule::Creature,
        predicate: &TargetPredicate::Legendary,
    }))),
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
    extras: &CardExtras {
        enchant_legendary: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const REANIMATE_AURA: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 32,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[Instruction::ReturnToBattlefield],
    ),
    ..CardRules::EMPTY
};

#[test]
fn legendary_aura_checks_noncast_entry_and_the_live_recipient_supertype() {
    let aura_card = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[
        (aura_card, &LEGENDARY_CREATURE_AURA),
        (Card::Divination, &REANIMATE_AURA),
    ]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let aura = spawn(&mut game, player, aura_card, Zone::Graveyard);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    let ordinary = put(&mut game, player, "Bear Cub", Zone::Battlefield);

    let mut impossible = game.clone();
    cast(&mut impossible, spell, Some(Target::Card(aura)));
    settle(&mut impossible);
    assert_eq!(impossible.object_view(aura).zone, Zone::Graveyard);

    let legend = put(
        &mut game,
        opponent,
        "Kellan, Inquisitive Prodigy",
        Zone::Battlefield,
    );
    let exact = game.object_ref(legend);
    cast(&mut game, spell, Some(Target::Card(aura)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let ineligible = game.object_ref(ordinary);
    reject(
        &mut game,
        Action::ChooseAuraAttachment { object: ineligible },
    );
    act(&mut game, Action::ChooseAuraAttachment { object: exact });
    settle(&mut game);
    assert_eq!(game.object_view(aura).attached_to, Some(exact));

    game.change_controller(exact, player);
    game.state_based_actions();
    assert_eq!(game.object_view(aura).attached_to, Some(exact));

    let ordinary_copy = game.copiable_recipe(ineligible);
    game.apply_temporary_copy(exact, ordinary_copy, CopyDeadline::EndOfTurn);
    game.state_based_actions();
    assert_eq!(game.object_view(legend).zone, Zone::Battlefield);
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
}

#[test]
fn sacrificing_an_aura_preserves_its_bearer_and_uses_last_known_shared_types() {
    const BOOST: EquipmentSpec = EquipmentSpec {
        stats: Stats {
            power: 1,
            toughness: 0,
        },
        keywords: Keywords::FIRST_STRIKE,
    };
    const AURA: CardRules = CardRules {
        effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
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
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::BoostBearerAndSharedTypes(BOOST)],
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            exhaust: false,
            sorcery: false,
            once_per_turn: false,
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::from_name("Bestial Bloodline").unwrap(), &AURA)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let bearer = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let allied = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let opposing = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let unrelated = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let card = cast_aura(&mut g, p, bearer);
    act(&mut g, activate(card));
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    assert_eq!(stats(&g, bearer), (2, 2));
    let branch = g.snapshot();
    g.move_object(bearer, Zone::Graveyard);
    settle(&mut g);
    for unit in [allied, opposing] {
        assert_eq!(stats(&g, unit), (3, 2));
        assert!(g.keywords(unit).contains(Keywords::FIRST_STRIKE));
    }
    assert!(!g.keywords(unrelated).contains(Keywords::FIRST_STRIKE));
    let late = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    assert!(!g.keywords(late).contains(Keywords::FIRST_STRIKE));
    g.restore(&branch).unwrap();
    // Changing the bearer to a Giant before it leaves replaces the
    // recorded Bear type without changing the paid Aura cost.
    let mut original = g.clone();
    settle(&mut original);
    assert_eq!(stats(&original, bearer), (3, 2));
    assert!(original.keywords(bearer).contains(Keywords::FIRST_STRIKE));
    let change = put(&mut g, p, "Giant Growth", Zone::Hand);
    cast(&mut g, change, Some(Target::Card(bearer)));
    let packet = g.state.stack.last().unwrap().clone();
    g.set_creature_types(&packet, Subject::Targets, &["Giant"]);
    assert!(!g.has_subtype(bearer, "Bear"));
    g.move_object(bearer, Zone::Exile);
    settle(&mut g);
    assert_eq!(stats(&g, allied), (2, 2));
    assert_eq!(stats(&g, unrelated), (4, 3));
    assert!(g.keywords(unrelated).contains(Keywords::FIRST_STRIKE));
}
