pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(SORCERY_KIND)),
        &[Instruction::CounterSpellThenSearchItsControllerIfGraveyardTypes(4)],
    ),
    ..CardRules::EMPTY
};
