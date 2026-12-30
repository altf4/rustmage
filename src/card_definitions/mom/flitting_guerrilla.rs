const CREATURE_OR_BATTLE: TargetRule = TargetRule::in_your_graveyard(CREATURE_KIND | BATTLE_KIND);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::dies(&[
            Instruction::mill(PlayerSet::Each, 2),
            Instruction::MayExileDepartedSource { skip: 1 },
            Instruction::ExileGraveyardArrival {
                from: TriggerObject::Source,
                result: ArrivalExile::Reflexive(1),
            },
        ]),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(CREATURE_OR_BATTLE),
            program: &[Instruction::PutTargetsInLibrary(LibraryPosition::TOP)],
        },
    ],
    ..CardRules::EMPTY
};
