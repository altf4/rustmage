pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[Instruction::ExileFromRevealedHandAndGraveyard {
            kinds: CREATURE_KIND | ARTIFACT_KIND,
        }],
    ),
    ..CardRules::EMPTY
};
