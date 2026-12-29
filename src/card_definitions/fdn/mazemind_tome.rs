// Direct typed behavior from complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::tap(&[Instruction::scry(1)]),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(2))
            },
            &[Instruction::draw(1)],
        ),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::StateCounterAtLeast {
            kind: CounterKind::Page,
            minimum: 4,
        },
        &[Instruction::ExileSourceGainLifeIfMoved(4)],
    )],
    extras: &CardExtras {
        activation_put_counters: &[(0, CounterKind::Page, 1), (1, CounterKind::Page, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
