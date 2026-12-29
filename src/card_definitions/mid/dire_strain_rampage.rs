pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(LAND_KIND | ARTIFACT_KIND | ENCHANTMENT_KIND)),
        &[Instruction::DestroyThenControllerMaySearchExtraBasicForLand],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            generic: 3,
            colored: [0, 0, 0, 1, 1, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
