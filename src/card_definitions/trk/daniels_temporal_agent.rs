// Complete pinned DanielsTemporalAgent.java and Oracle: the graveyard ability
// moves this exact card below its owner's library during cost payment.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::GraveyardBottomLibrary,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(generic(2)),
            &[Instruction::gain_life(2)],
        )
    }],
    ..CardRules::EMPTY
};
