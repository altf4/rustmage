// Direct typed land mana and animation abilities.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(4)),
            &[Instruction::animate(
                Subject::Source,
                &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::All,
                    base: Some((3, 3)),
                    keywords: Keywords::VIGILANCE,
                    duration: AnimationDuration::Permanent,
                },
            )],
        ),
    ],
    ..CardRules::EMPTY
};
