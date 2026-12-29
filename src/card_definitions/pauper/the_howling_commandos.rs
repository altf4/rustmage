pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(5)),
        &[
            Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 1, 1),
            Instruction::grant_group(
                BattlefieldGroup::Creatures(&[CreatureFilter::YOURS.with_subtype("Soldier")]),
                Keywords::VIGILANCE,
            ),
        ],
    )],
    ..CardRules::EMPTY
};
