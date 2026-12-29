// Adventure spell of Fell Horseman, with its own pinned Oracle face.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(1)),
        &[Instruction::ReturnToHand],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(1490)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
