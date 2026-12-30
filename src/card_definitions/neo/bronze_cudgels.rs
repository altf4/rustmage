pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(2)),
            &[Instruction::GrowAttachedByAbilityResolutions],
        ),
        ActivatedAbility::equip(generic(1)),
    ],
    ..CardRules::EMPTY
};
