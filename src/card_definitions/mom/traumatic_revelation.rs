// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::RevealTargetHandMayDiscard {
                kinds: CREATURE_KIND | BATTLE_KIND,
                skip_if_chosen: 1,
            },
            Instruction::CreateTokensEnteringWithCounters {
                token: Card::from_catalogue_id(6068),
                amount: 1,
                kind: CounterKind::PlusOne,
                counters: AmountValue::Fixed(3),
            },
        ],
    ),
    ..CardRules::EMPTY
};
