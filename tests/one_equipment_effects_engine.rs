use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const BONUS: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::EquippedCreaturesYouControl,
    condition: None,
    power: None,
    toughness: None,
    bonus_power: 1,
    bonus_toughness: 1,
    keywords: Keywords::NONE,
    cannot_block_subtype: None,
};
const EQUIPMENT: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 16,
        relation: 0,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    },
    predicate: &TargetPredicate::Subtype("Equipment"),
};
const ATTACH_ON_ENTRY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PermanentEntersYou {
            kinds: 0,
            nontoken: false,
            subtype: Some("Cat"),
            include_source: true,
        },
        targets: TargetPlan::Single(TargetSpec {
            rule: EQUIPMENT,
            min: 0,
            max: 1,
        }),
        program: &[Instruction::AttachTargetEquipmentToEntering],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::LiveBonus(0, BONUS)],
    }],
    extras: &CardExtras {
        live_static_effects: &[BONUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const PROTECT_EQUIPPED: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::GrantControlledEquippedCreatures(
            Keywords::INDESTRUCTIBLE,
        )],
    ),
    ..CardRules::EMPTY
};
const DESTROY_EQUIPPED: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::MayIfTargetIsEquipped { group: 0, skip: 1 },
            Instruction::DestroyAllEquipmentAttachedToTarget { group: 0 },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn entering_cat_keeps_its_exact_recipient_and_the_bonus_tracks_equipped_creatures() {
    let provider = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &ATTACH_ON_ENTRY)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        spawn(&mut game, player, provider, Zone::Battlefield);
        let cat = put(&mut game, player, "Savannah Lions", Zone::Hand);
        let equipment = put(&mut game, player, "Short Bow", Zone::Battlefield);
        let opposing = put(&mut game, player.other(), "Short Bow", Zone::Battlefield);
        cast(&mut game, cat, None);
        for _ in 0..8 {
            if matches!(game.state.pending, Pending::Targets { .. }) {
                break;
            }
            choose(&mut game, |action| {
                matches!(action, Action::Pass | Action::PutTrigger { .. })
            });
        }
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(opposing),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(equipment),
            },
        );
        let exact = game.object_ref(cat);
        let saved = game.snapshot();

        settle(&mut game);
        assert_eq!(game.object_view(equipment).attached_to, Some(exact));
        let with_bonus = stats(&game, cat);
        game.change_controller(game.object_ref(equipment), player.other());
        assert_eq!(stats(&game, cat), with_bonus);
        game.unattach(game.object_ref(equipment));
        assert_eq!(stats(&game, cat), (2, 1));

        game.restore(&saved).unwrap();
        game.move_object(cat, Zone::Exile);
        settle(&mut game);
        assert_eq!(game.object_view(equipment).attached_to, None);
    }
}

#[test]
fn equipped_keyword_grant_locks_the_cohort_and_optional_destruction_uses_one_batch() {
    let _rules = fixture_rules::activate(&[
        (Card::Shock, &PROTECT_EQUIPPED),
        (Card::from_name("Opt").unwrap(), &DESTROY_EQUIPPED),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let protected = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let other = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let foreign = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        let first = put(&mut game, player.other(), "Short Bow", Zone::Battlefield);
        let second = put(&mut game, player, "Short Bow", Zone::Battlefield);
        let third = put(&mut game, player, "Short Bow", Zone::Battlefield);
        assert!(game.attach_equipment(game.object_ref(first), game.object_ref(protected)));
        assert!(game.attach_equipment(game.object_ref(second), game.object_ref(protected)));
        assert!(game.attach_equipment(game.object_ref(third), game.object_ref(foreign)));

        let grant = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, grant, Some(Target::Card(foreign)));
        settle(&mut game);
        assert!(game.keywords(protected).contains(Keywords::INDESTRUCTIBLE));
        assert!(!game.keywords(foreign).contains(Keywords::INDESTRUCTIBLE));
        game.attach_equipment(game.object_ref(third), game.object_ref(other));
        assert!(!game.keywords(other).contains(Keywords::INDESTRUCTIBLE));

        let blast = put(&mut game, player, "Opt", Zone::Hand);
        cast(&mut game, blast, Some(Target::Card(protected)));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let saved = game.snapshot();
        let accept = Action::ChooseOptional { accept: true };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == accept)
            .unwrap();
        let mut branch = game.clone();
        branch.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, accept);
        assert_eq!(game.snapshot(), branch.snapshot());
        assert_eq!(game.object_view(first).zone, Zone::Graveyard);
        assert_eq!(game.object_view(second).zone, Zone::Graveyard);
        assert_eq!(game.object_view(third).zone, Zone::Battlefield);
        assert!(game.keywords(protected).contains(Keywords::INDESTRUCTIBLE));

        branch.restore(&saved).unwrap();
        act(&mut branch, Action::ChooseOptional { accept: false });
        assert_eq!(branch.object_view(first).zone, Zone::Battlefield);
        assert_eq!(branch.object_view(second).zone, Zone::Battlefield);
    }
}

#[test]
fn a_live_color_bonus_is_independent_of_control() {
    const BLUE: LiveStaticEffect = LiveStaticEffect {
        recipients: LiveStatRecipients::ColoredCreatures(ChoiceColor::Blue),
        ..BONUS
    };
    const SOURCE: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::LiveBonus(0, BLUE)],
        }],
        extras: &CardExtras {
            live_static_effects: &[BLUE],
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::from_name("Short Bow").unwrap(), &SOURCE)]);
    let mut g = scenario(Player::P0);
    let provider = put(&mut g, Player::P0, "Short Bow", Zone::Battlefield);
    let unit = put(&mut g, Player::P1, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&g, unit), (2, 2));
    g.set_color_effects(&[unit], 3, AnimationDuration::EndOfTurn);
    assert_eq!(stats(&g, unit), (3, 3));
    g.move_object(provider, Zone::Hand);
    assert_eq!(stats(&g, unit), (2, 2));
}
#[test]
fn other_enchantments_get_upkeep_triggers_for_their_own_controllers() {
    const SOURCE: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::OtherEnchantmentStepTrigger(0)],
        }],
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        }],
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::from_name("Glorious Anthem").unwrap(), &SOURCE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Glorious Anthem", Zone::Battlefield);
    let recipient = put(&mut g, p.other(), "Impact Tremors", Zone::Battlefield);
    g.state.step = Step::End;
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.stack.last().unwrap().source.unwrap().id, recipient);
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 21);
    assert_eq!(g.state.players[p.index()].life, 20);
}
