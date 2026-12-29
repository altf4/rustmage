pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: ENCHANTMENT_KIND,
            relation: CastRelation::You,
            ..DepartureRule::DIES
        }),
        &[Instruction::create_tokens(Card(5323), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::DEATHTOUCH,
        }],
    )],
    ..CardRules::EMPTY
};
