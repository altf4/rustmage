pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(2)),
        one(object(
            CREATURE_KIND | LAND_KIND | ARTIFACT_KIND | ENCHANTMENT_KIND,
        )),
        &[Instruction::CopyTargetOntoSourceUntilEnd(
            &CopyExceptions::NONE,
        )],
    )],
    ..CardRules::EMPTY
};
