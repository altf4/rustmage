pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT),
        &[
            Instruction::DESTROY,
            Instruction::AddMana(ManaProduction::colored(ChoiceColor::Green, 3)),
        ],
    ),
    ..CardRules::EMPTY
};
