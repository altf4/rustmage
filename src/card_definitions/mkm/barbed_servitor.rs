const OPPONENT: TargetPlan = one(TargetRule::OPPONENT);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::INDESTRUCTIBLE,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::Suspect {
            subject: Subject::Source,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            &[Instruction::draw(1), Instruction::lose_life(1)],
        ),
        TriggeredAbility {
            condition: TriggerCondition::SelfDamaged,
            targets: OPPONENT,
            program: &[Instruction::LoseLife(
                PlayerSet::Targeted,
                AmountValue::DamageReceivedAmount,
            )],
        },
    ],
    ..CardRules::EMPTY
};
