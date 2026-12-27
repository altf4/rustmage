// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ControlledInstantSorceryColorKeywords {
                colors: 1 << ChoiceColor::Red.index(),
                keywords: Keywords::LIFELINK,
            },
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LifeGainedFromWhiteInstantSorcery,
        targets: one(TargetRule::Union(&[
            TargetRule::Creature,
            TargetRule::Player {
                opponent_only: false,
            },
        ])),
        program: &[Instruction::Damage(3)],
    }],
    ..CardRules::EMPTY
};
