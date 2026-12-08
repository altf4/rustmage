pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledCreatureTrigger {
            ability: 1,
            other: false,
            nontoken: false,
        }],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::ControlledSubtypeAttackDeclaration("Elf"),
            targets: TargetPlan::NONE,
            program: &[Instruction::GrowDeclaredAttackers {
                power: 0,
                toughness: 0,
                keywords: Keywords::DEATHTOUCH,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::OncePerTurn(
                &TriggerCondition::ManaAbilityResolved,
            )),
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCountersScaled {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: AmountValue::ManaAbilityOutput,
            }],
        },
    ],
    ..CardRules::EMPTY
};
