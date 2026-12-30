pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(4)),
            &[
                Instruction::TapCreaturesForActivationMana,
                Instruction::draw(1),
            ],
        )
    }],
    ..CardRules::EMPTY
};
