pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[Instruction::ExileNonlandFromRevealedHandOrGraveyard],
    ),
    activated: &[ActivatedAbility::cycling(generic(1))],
    ..CardRules::EMPTY
};
