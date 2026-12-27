// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::ReturnToHand,
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    extras: &CardExtras {
        self_cast_timing: Some(SelfCastTiming::FlashWhileControlSubtype("Merfolk")),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
