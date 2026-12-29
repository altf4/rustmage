// The second activation is a mana ability with its tap and graveyard exile paid together.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility::tap(&[Instruction::mill(PlayerSet::Controller, 1)]),
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ExileGraveyard,
                    filter: SacrificeFilter::ANY,
                }),
                ..ActivationCost::TAP
            },
            &[Instruction::AddMana(ManaProduction::any_color(1))],
        ),
    ],
    ..CardRules::EMPTY
};
