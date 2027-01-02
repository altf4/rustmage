pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::one(TargetRule::Any),
        ]),
        &[Instruction::power_damage(&[0], 1)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(20001)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
