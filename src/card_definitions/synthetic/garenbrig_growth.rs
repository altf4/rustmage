// Adventure spell of Virtue of Strength, with its own pinned Oracle face.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(CREATURE_KIND | LAND_KIND)),
        &[Instruction::RETURN_TO_HAND],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(4909)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
