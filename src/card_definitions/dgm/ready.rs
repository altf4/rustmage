pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_CREATURES,
            BattlefieldGroupEffect::ModifyThenUntap {
                stats: Stats {
                    power: 0,
                    toughness: 0,
                },
                keywords: Keywords::INDESTRUCTIBLE,
            },
        )],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(20043)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
