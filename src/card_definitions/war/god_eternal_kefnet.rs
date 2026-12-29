const RETURN: TriggeredAbility = TriggeredAbility::untargeted(
    TriggerCondition::BattlefieldDeparture(DepartureRule {
        subject: DepartureSubject::SelfOnly,
        destinations: &[crate::engine::Zone::Graveyard, crate::engine::Zone::Exile],
        ..DepartureRule::ANY
    }),
    &[
        Instruction::may_if(OptionalCondition::DepartedSourceInGraveyardOrExile, 1),
        Instruction::PutDepartedSourceNthFromTop(3),
    ],
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::RevealFirstDraw { trigger: 0 }],
    }],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::RevealedFirstDraw,
            &[Instruction::CopyRevealedDrawMayCast {
                generic_reduction: 2,
            }],
        ),
        RETURN,
    ],
    ..CardRules::EMPTY
};
