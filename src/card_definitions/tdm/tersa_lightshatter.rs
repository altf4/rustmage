// Source-audited direct typed definition; see paired provenance.
const GRAVE: CountFilter = CountFilter::in_your_graveyard(0);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::HASTE,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::discard_up_to_draw(2)]),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                event: &TriggerCondition::SelfAttacks,
                guard: StepGuard::at_least(StatValue::Count(GRAVE), 7),
            },
            &[Instruction::ExileRandomGraveyardPlayThisTurn],
        ),
    ],
    ..CardRules::EMPTY
};
