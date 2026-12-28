// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Discarded {
            relation: CastRelation::You,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayMana {
                cost: ManaCost {
                    generic: 1,
                    colored: [0; 6],
                },
                skip: 2,
            },
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
            Instruction::gain_life(2),
        ],
    }],
    ..CardRules::EMPTY
};
