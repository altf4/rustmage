pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::CANT_BLOCK,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::WHITE),
        one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        &[
            Instruction::PhyrexianActivationCost(ChoiceColor::White),
            Instruction::ChooseColor,
            Instruction::GrantToxic {
                subject: Subject::Targets,
                amount: 1,
                duration: AnimationDuration::EndOfTurn,
            },
            Instruction::GrantChosenColorHexproof(Subject::Targets),
            Instruction::CannotBeBlockedByChosenColor(Subject::Targets),
        ],
    )],
    extras: &CardExtras {
        toxic: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
