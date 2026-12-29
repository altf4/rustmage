// Directly authored from the pinned Oracle and XMage implementation.
const PROWESS: TriggeredAbility = TriggeredAbility::PROWESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::TRAMPLE,
    triggers: &[PROWESS],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue])),
            &[
                Instruction::PhyrexianActivationCost(ChoiceColor::Blue),
                Instruction::TransformSource,
            ],
        )
    }],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
