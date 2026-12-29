use rustmage_core::engine::Zone;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDepartureBatch(DepartureRule {
            kinds: CREATURE_KIND,
            relation: CastRelation::You,
            subject: DepartureSubject::Other,
            destinations: &[
                Zone::Hand,
                Zone::Library,
                Zone::Exile,
                Zone::Command,
                Zone::Stack,
            ],
            ..DepartureRule::ANY
        }),
        &[Instruction::draw(1)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue]))
        },
        one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        &[Instruction::RETURN_TO_HAND],
    )],
    ..CardRules::EMPTY
};
