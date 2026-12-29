pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::TAP
            },
            &[Instruction::AddMana(ManaProduction::any_color(1))],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(2)),
            &[Instruction::animate(
                Subject::Source,
                &AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Named(&["Shapeshifter"]),
                    base: Some((3, 3)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
            )],
        ),
    ],
    ..CardRules::EMPTY
};
