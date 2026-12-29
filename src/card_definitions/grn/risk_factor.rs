pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::may_for(PlayerSet::Targeted, 2),
            Instruction::damage(4),
            Instruction::Skip(1),
            Instruction::draw(3),
        ],
    ),
    extras: &CardExtras {
        jump_start: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
