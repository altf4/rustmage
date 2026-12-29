// Sample X once and resolve each incubation as its own token creation event.
const INCUBATE: Instruction = Instruction::CreateTokensEnteringWithCounters {
    token: Card::from_catalogue_id(6068),
    amount: 1,
    kind: CounterKind::PlusOne,
    counters: AmountValue::RememberedCount,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::RememberCount(AmountValue::Stat(StatValue::CONTROLLER_LANDS)),
            INCUBATE,
            INCUBATE,
        ],
    ),
    ..CardRules::EMPTY
};
