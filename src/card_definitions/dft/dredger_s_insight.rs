// Only artifact/creature departures trigger life; recovery is limited to this mill batch.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::CardsLeaveGraveyard(17),
            &[Instruction::gain_life(1)],
        ),
        TriggeredAbility::enters(&[
            Instruction::mill(PlayerSet::Controller, 4),
            Instruction::may_recover_milled(MilledFilter::Kinds(
                CREATURE_KIND | LAND_KIND | ARTIFACT_KIND,
            )),
        ]),
    ],
    ..CardRules::EMPTY
};
