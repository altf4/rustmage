const CAT_BONUS: StaticModifier = StaticModifier {
    own_turn: false,
    requires_life_gain: false,
    filter: CreatureFilter {
        subtype: Some("Cat"),
        ..CreatureFilter::OTHER_YOURS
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
            StaticAbilityFragment::StaticModifier(CAT_BONUS),
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::ControlledSubtypes(&["Cat"]),
            combat_only: true,
            opponent_only: false,
            one_or_more: true,
        },
        targets: TargetPlan::up_to(
            1,
            TargetRule::permanent(16 | 32, TargetRelation::DamagedPlayer),
        ),
        program: &[Instruction::DESTROY],
    }],
    ..CardRules::EMPTY
};
