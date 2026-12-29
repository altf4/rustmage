// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[Instruction::return_targets(ReturnSpec::OWNER)],
    ),
    extras: &CardExtras {
        self_cast_timing: Some(SelfCastTiming::FlashWithGraveyardManaValues(5)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
