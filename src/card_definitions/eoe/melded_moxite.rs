pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&Instruction::may_discard_to_draw(
        1, 2,
    ))],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(3)).with_self_sacrifice(),
        &[Instruction::create_tapped_tokens(Card(5309), 1)],
    )],
    ..CardRules::EMPTY
};
