// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::mill(PlayerSet::Controller, 3)]),
        TriggeredAbility::dies(&[
            Instruction::MayExileDepartedSource { skip: 1 },
            Instruction::ExileGraveyardArrival {
                from: TriggerObject::Source,
                result: ArrivalExile::Reflexive(2),
            },
        ]),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            program: &[Instruction::PutTargetsInLibrary(LibraryPosition::TOP)],
        },
    ],
    ..CardRules::EMPTY
};
