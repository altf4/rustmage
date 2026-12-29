pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::dies(&[
        Instruction::MayPayMana {
            cost: ManaCost::with_symbols(0, &[ChoiceColor::Blue]),
            skip: 1,
        },
        Instruction::draw(1),
    ])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::TAP
        },
        one(TargetRule::CREATURE),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::FLYING,
        }],
    )],
    ..CardRules::EMPTY
};
