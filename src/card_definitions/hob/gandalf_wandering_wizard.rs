// Direct full Oracle translation; owner draws even when another player activates.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility::ward::<3>()],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(6)),
        &[
            Instruction::ShuffleSourceIntoOwnerLibrary,
            Instruction::Draw(PlayerSet::SourceOwner, AmountValue::Fixed(3)),
        ],
    )],
    ..CardRules::EMPTY
};
