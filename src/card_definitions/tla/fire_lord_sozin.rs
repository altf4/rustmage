// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility::attacks(&[Instruction::AddCombatRed(AmountValue::Fixed(3))]),
        TriggeredAbility::untargeted(
            TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            &[Instruction::PayXReflexive { ability: 2 }],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::up_to(
                usize::MAX,
                TargetRule::Grouped {
                    base: &TargetRule::graveyard(CREATURE_KIND, TargetRelation::DamagedPlayer),
                    constraint: TargetGroupConstraint::TotalManaValueAtMostX,
                },
            ),
            program: &[Instruction::return_targets(ReturnSpec::YOUR_CONTROL)],
        },
    ],
    ..CardRules::EMPTY
};
