pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::dies(&[
        Instruction::may_pay(
            &[ResolutionCost::mana(ManaCost::with_symbols(
                0,
                &[ChoiceColor::Blue],
            ))],
            1,
        ),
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
