pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::graveyard(0, TargetRelation::Any)),
        program: &[Instruction::EXILE],
    }],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::TAP.with_self_sacrifice(),
            &[Instruction::ExileGraveyard(PlayerSet::Opponent)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(1)).with_self_sacrifice(),
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
