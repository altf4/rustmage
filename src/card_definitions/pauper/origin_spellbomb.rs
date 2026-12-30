pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::dies(&[
        Instruction::may_pay(&[ResolutionCost::mana(ManaCost::WHITE)], 1),
        Instruction::draw(1),
    ])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(1)).with_self_sacrifice(),
        &[Instruction::create_tokens(Card(15266), 1)],
    )],
    ..CardRules::EMPTY
};
