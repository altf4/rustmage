pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[Instruction::ReturnToBattlefieldSuspected],
    ),
    ..CardRules::EMPTY
};
