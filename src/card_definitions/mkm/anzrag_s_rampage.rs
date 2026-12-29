pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::affect_group(
                BattlefieldGroup::ControlledBy {
                    players: PlayerSet::Opponent,
                    kinds: ARTIFACT_KIND,
                },
                BattlefieldGroupEffect::Destroy,
            ),
            Instruction::ExileTopLibraryRemember {
                players: PlayerSet::Controller,
                amount: AmountValue::Stat(
                    StatValue::ArtifactsPutIntoGraveyardsFromBattlefieldThisTurn,
                ),
            },
            Instruction::SelectMilled(MilledSelectionSpec {
                filter: MilledFilter::Kinds(CREATURE_KIND),
                count: MilledCount::Range {
                    minimum: 0,
                    maximum: 1,
                },
                destination: MilledDestination::BattlefieldWithHasteAndReturn { ability: 0 },
            }),
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnDelayedBattlefieldObjectsToHand],
    }],
    ..CardRules::EMPTY
};
