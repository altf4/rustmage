pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grant_group(
                BattlefieldGroup::YOUR_CREATURES,
                Keywords::FIRST_STRIKE.union(Keywords::VIGILANCE),
            ),
            Instruction::CombatAndMainAfterCurrentMain(1),
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11481)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
