const TAP: ActivatedAbility = ActivatedAbility::TAP_BLACK;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        TAP,
        ActivatedAbility {
            program: &[Instruction::GrantCreatureGraveyardCastThisTurn {
                entry_counter: Some(CounterKind::Finality),
                additional_types: &["Vampire"],
            }],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
