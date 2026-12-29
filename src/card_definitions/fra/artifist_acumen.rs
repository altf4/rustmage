pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::FIRST_STRIKE),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
