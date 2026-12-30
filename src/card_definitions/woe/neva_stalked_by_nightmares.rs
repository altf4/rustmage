// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::in_your_graveyard(
                CREATURE_KIND | ENCHANTMENT_KIND,
            )),
            program: &[Instruction::RETURN_TO_HAND],
        },
        TriggeredAbility::on_departure(
            DepartureRule {
                kinds: ENCHANTMENT_KIND,
                ..DepartureRule::YOUR_PERMANENT_DIES
            },
            &[
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
                Instruction::scry(1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
