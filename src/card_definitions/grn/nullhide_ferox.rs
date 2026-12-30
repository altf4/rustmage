// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::HEXPROOF,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControllerCannotCastNoncreatureSpells],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::BattlefieldAnyPlayer,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(generic(2)),
            &[Instruction::RemoveAbilities {
                subject: Subject::Source,
                duration: AnimationDuration::EndOfTurn,
            }],
        )
    }],
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::OpponentDiscardToBattlefield),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
