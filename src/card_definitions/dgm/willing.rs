pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::grant_group(
            BattlefieldGroup::YOUR_CREATURES,
            Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
        )],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(20043)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
