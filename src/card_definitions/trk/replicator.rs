// Complete Oracle behavior, checked against pinned XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5246),
        1,
    )])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(2))
        },
        one(TargetRule::Filtered {
            base: &TargetRule::your_permanent(0),
            predicate: &TargetPredicate::Token,
        }),
        &[Instruction::CreateCopyToken {
            players: PlayerSet::Controller,
            subject: Subject::Targets,
            amount: AmountValue::Fixed(1),
            tapped: true,
            exceptions: CopyExceptions::NONE,
        }],
    )],
    ..CardRules::EMPTY
};
