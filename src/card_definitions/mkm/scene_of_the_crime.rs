pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::TapPermanents(1),
                    filter: SacrificeFilter::OTHER_CREATURE,
                }),
                ..ActivationCost::TAP
            },
            &[Instruction::AddMana(ManaProduction::any_color(1))],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(2)).with_self_sacrifice(),
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
