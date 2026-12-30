pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::protection_from_color(ChoiceColor::Blue),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::GREEN),
        &[Instruction::ChooseGrantKeywords {
            subject: Subject::Source,
            choices: &[Keywords::REACH, Keywords::TRAMPLE, Keywords::HASTE],
        }],
    )],
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
