pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: one(TargetRule::ManaValueAtMost {
            base: &TargetRule::in_your_graveyard(1),
            amount: AmountValue::DamageEventAmount,
            maximum: None,
        }),
        program: &[
            Instruction::May { skip: 1 },
            Instruction::ReturnTargets(ReturnSpec::OWNER),
        ],
    }],
    keywords: Keywords::VIGILANCE.union(Keywords::TRAMPLE),
    ..CardRules::EMPTY
};
