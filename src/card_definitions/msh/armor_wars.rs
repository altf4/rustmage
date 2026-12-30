// Direct typed behavior for all three frozen Oracle chapters.
const ARTIFACTS: CountFilter = CountFilter::controlled(ARTIFACT_KIND);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[
                Instruction::may(2),
                Instruction::Draw(
                    PlayerSet::Controller,
                    AmountValue::Stat(StatValue::Count(ARTIFACTS)),
                ),
                Instruction::Draw(PlayerSet::Opponent, AmountValue::Fixed(1)),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::ReduceArtifactSpellCostsThisTurn(1)],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::damage_amount(AmountValue::Stat(
                StatValue::GreatestManaValue(ARTIFACTS),
            ))],
        },
    ],
    ..CardRules::EMPTY
};
