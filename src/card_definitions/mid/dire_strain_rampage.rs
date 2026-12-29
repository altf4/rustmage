pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(LAND_KIND | ARTIFACT_KIND | ENCHANTMENT_KIND)),
        &[Instruction::DestroyThenControllerMaySearchExtraBasicForLand],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(
            3,
            &[ChoiceColor::Red, ChoiceColor::Green],
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
