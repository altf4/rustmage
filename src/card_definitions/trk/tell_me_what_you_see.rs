// Oracle and official Star Trek release notes reviewed; XMage class absent at the pinned revision.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::OPPONENT),
            program: &[
                Instruction::may_for(PlayerSet::Targeted, 2),
                Instruction::draw(1),
                Instruction::Skip(2),
                Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(4)),
                Instruction::surveil(1),
            ],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::FaceDilemma(CastRelation::You),
            &[
                Instruction::may(1),
                Instruction::ReturnSourceToHand(TargetZone::Battlefield),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
