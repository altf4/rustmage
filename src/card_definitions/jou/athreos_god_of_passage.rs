pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::INDESTRUCTIBLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::SourceNoncreatureBelowDevotion {
            colors: colors::WHITE | colors::BLACK,
            minimum: 7,
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: CREATURE_KIND,
            subject: DepartureSubject::OtherOwnedBySourceController,
            destinations: &[crate::engine::Zone::Graveyard],
            ..DepartureRule::ANY
        }),
        targets: one(TargetRule::OPPONENT),
        program: &[
            Instruction::MayPayCosts {
                payer: PlayerSet::Targeted,
                costs: &[ResolutionCost::life(AmountValue::Fixed(3))],
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::ReturnEventCardToHand,
        ],
    }],
    ..CardRules::EMPTY
};
