// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::surveil(1)])],
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(generic(1)),
            &[Instruction::AddMana(
                ManaProduction::AnyColorChangingSource(1),
            )],
        )
    }],
    ..CardRules::EMPTY
};
