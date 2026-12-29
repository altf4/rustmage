pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::any_color(2),
            quality: &ManaQuality::restricted(ManaRestriction::CastFromOwnGraveyard),
        })]),
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(
                    0,
                    &[ChoiceColor::Blue, ChoiceColor::Green],
                ))
            },
            one(TargetRule::OwnedExileWithFlashback),
            &[Instruction::RETURN_TO_HAND],
        ),
    ],
    ..CardRules::EMPTY
};
