// Adventure spell of Virtue of Knowledge, with its own pinned Oracle face.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_ABILITY),
        &[Instruction::COPY_TARGET_ABILITY],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(4906)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
