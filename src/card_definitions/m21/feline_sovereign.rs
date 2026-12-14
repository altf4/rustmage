const CAT_BONUS: StaticModifier = StaticModifier {
    own_turn: false,
    requires_life_gain: false,
    filter: CreatureFilter {
        relation: 0,
        other: true,
        subtype: Some("Cat"),
        keyword: Keywords::NONE,
        attacking: false,
        tokens: None,
        artifact: false,
    },
    stats: Stats {
        power: 1,
        toughness: 1,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::OtherControlledSubtypeProtection {
                subtype: "Cat",
                from: "Dog",
            },
            StaticAbilityFragment::StaticModifier(0, CAT_BONUS),
        ],
    }],
    extras: &CardExtras {
        static_modifiers: &[CAT_BONUS],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSubtypeCombatDamagePlayerCohort(&["Cat"]),
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::DamagedPlayerPermanent { kinds: 16 | 32 },
            min: 0,
            max: 1,
        }),
        program: &[Instruction::Destroy],
    }],
    ..CardRules::EMPTY
};
