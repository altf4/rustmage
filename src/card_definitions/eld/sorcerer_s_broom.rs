pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Sacrificed {
            filter: SacrificeFilter {
                kinds: 0,
                other: true,
                nonland: false,
                tokens: None,
                keywords: Keywords::NONE,
                source_only: false,
                subtype: None,
                artifact_enchantment_or_token: false,
            },
            own_turn: false,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayMana {
                cost: generic(3),
                skip: 1,
            },
            Instruction::CreateCopyToken {
                subject: Subject::Source,
                amount: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};
