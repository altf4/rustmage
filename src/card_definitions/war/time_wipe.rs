pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseControlledPermanentToHand(SacrificeFilter::CREATURE),
            Instruction::affect_group(BattlefieldGroup::CREATURES, BattlefieldGroupEffect::Destroy),
        ],
    ),
    ..CardRules::EMPTY
};
