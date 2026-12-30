pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::dies(&[
        Instruction::may_pay(&[ResolutionCost::mana(ManaCost::BLACK)], 1),
        Instruction::draw(1),
    ])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP.with_self_sacrifice(),
        one(TargetRule::PLAYER),
        &[Instruction::ExileGraveyard(PlayerSet::Targeted)],
    )],
    ..CardRules::EMPTY
};
