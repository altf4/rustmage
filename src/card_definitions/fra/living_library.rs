// Directly authored from pinned Oracle and XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(6)).with_self_sacrifice(),
        one(TargetRule::opposing_permanent(
            CREATURE_KIND | PLANESWALKER_KIND,
        )),
        &[Instruction::ShuffleTargetIntoLibrary],
    )],
    ..CardRules::EMPTY
};
