// Adventure spell of Virtue of Persistence, with its own pinned Oracle face.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, -3, -3),
            Instruction::gain_life(2),
        ],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(4908)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
