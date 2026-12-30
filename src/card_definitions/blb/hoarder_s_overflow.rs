// Direct typed behavior from complete pinned Oracle and XMage sources.
const STASH: &[Instruction] = &[Instruction::put_counters(
    Subject::Source,
    CounterKind::Stash,
    1,
)];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(STASH),
        TriggeredAbility::untargeted(TriggerCondition::Expend(4), STASH),
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red])).with_self_sacrifice(),
        &[
            Instruction::discard_hand(PlayerSet::Controller),
            Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::SourceCounterQuantity(CounterKind::Stash),
            ),
        ],
    )],
    ..CardRules::EMPTY
};
