// Direct typed behavior from complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::mill(PlayerSet::Targeted, 4)],
    }],
    activated: &[
        ActivatedAbility::TAP_BLUE,
        ActivatedAbility::TAP_BLACK,
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                2,
                &[ChoiceColor::Blue, ChoiceColor::Black],
            )),
            &[Instruction::ChangeForm {
                subject: Subject::Source,
                mode: AnimationTypeMode::AddCreature,
                spec: &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Shark"]),
                    base: Some((4, 4)),
                    keywords: Keywords::DEATHTOUCH,
                    duration: AnimationDuration::EndOfTurn,
                },
                colors: Some(2 | 4),
                base_size: None,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
