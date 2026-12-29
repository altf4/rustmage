pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::tap(&[
        Instruction::AddMana(ManaProduction::colored(ChoiceColor::Black, 1)),
        Instruction::damage_players(PlayerSet::Controller, 1),
    ])],
    ..CardRules::EMPTY
};
