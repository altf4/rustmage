pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::LAND,
            predicate: &TargetPredicate::Nonbasic,
        }),
        &[Instruction::ExileTargetAndSearchItsController {
            draw_for_hand: false,
        }],
    ),
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
