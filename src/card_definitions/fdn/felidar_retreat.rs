// Directly authored from complete pinned Oracle and XMage executable behavior.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LandEntersYou,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Create a 2/2 white Cat Beast creature token.",
                targets: TargetPlan::NONE,
                program: &[Instruction::create_tokens(Card(5337), 1)],
            },
            SpellMode {
                text: "Put a +1/+1 counter on each creature you control. Those creatures gain vigilance until end of turn.",
                targets: TargetPlan::NONE,
                program: &[
                    Instruction::PutCreatureCounters {
                        creatures: CreatureSet::YOURS,
                        kind: CounterKind::PlusOne,
                        amount: 1,
                        remember: false,
                    },
                    Instruction::grant_creatures(CreatureSet::YOURS, Keywords::VIGILANCE),
                ],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
