use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    const SPELL: CardRules = CardRules {
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::Madness,
            &[Instruction::OfferMadnessCastWithX(ManaCost::RED)],
        )],
        ..spell(&[Instruction::DamagePlayers(
            PlayerSet::Opponent,
            AmountValue::MadnessXOr(2),
        )])
    };
    let mut t = Deal::new(&["Olivia's Dragoon", "Fiery Temper"])
        .rules("Fiery Temper", &SPELL)
        .start(audit);
    t.resolve("Olivia's Dragoon");
    t.announce_ability("Olivia's Dragoon", 0);
    let card = t.id("Fiery Temper");
    let hand = t.game().object_ref(card);
    t.act(Action::ChooseAdditionalCost { object: hand });
    t.finish_payment();
    let exile = t.game().object_ref(card);
    assert_ne!(hand, exile);
    assert_eq!(t.game().object_view(card).zone, Zone::Exile);
    t.pass();
    assert_eq!(t.kind(), K::ResolutionCasts);
    t.reject(Action::CastExiledDuringResolution {
        object: hand,
        face: CastFace::Normal,
    });
    t.act(Action::CastExiledDuringResolution {
        object: exile,
        face: CastFace::Normal,
    });
    assert_eq!(t.kind(), K::X);
    let own = t.game().observe(P0).x_choice.unwrap();
    assert!(own.contains(0) && own.contains(2));
    assert!(t.game().observe(P1).x_choice.is_none());
    t.act(Action::ChooseX { value: 0 });
    t.pay();
    if t.kind() == K::ResolutionCasts {
        t.act(Action::FinishResolutionCasts);
    }
    let spell = t.game().state.stack.last().unwrap();
    assert_eq!(spell.cast.unwrap().method, CastMethod::Madness);
    assert_eq!(spell.x, Some(0));
    assert_eq!(spell.mana_value(), 3);
    t.pass();
    assert_eq!(t.game().state.players[P1.index()].life, 20);
    drop(t);
    granted_replacement(audit);
}

fn granted_replacement(audit: &mut Audit) {
    const PROVIDER: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::GrantMadnessToOwnedVampireCreatures],
        }],
        ..opener(2, 1)
    };
    let mut t = Deal::new(&[
        "Olivia's Dragoon",
        "Vampire Noble",
        "Twins of Maurer Estate",
    ])
    .rules("Vampire Noble", &PROVIDER)
    .start(audit);
    t.resolve("Olivia's Dragoon");
    t.announce_ability("Olivia's Dragoon", 0);
    let twins = t.id("Twins of Maurer Estate");
    let hand = t.game().object_ref(twins);
    t.act(Action::ChooseAdditionalCost { object: hand });
    if t.kind() != K::ZoneReplacement {
        t.finish_payment();
    }
    assert_eq!(t.kind(), K::ZoneReplacement);
    assert!(t.game().observe(P1).zone_replacement_choice.is_none());
    let exact = t.game().observe(P0).zone_replacement_choice.unwrap();
    assert_eq!(exact.card, Some(named("Twins of Maurer Estate")));
    assert_eq!(
        exact.choices,
        [
            ZoneReplacementKind::Madness,
            ZoneReplacementKind::MadnessForPrintedMana
        ]
    );
    t.act(Action::ChooseZoneReplacement {
        effect: ZoneReplacementKind::MadnessForPrintedMana,
    });
    let exile = t.game().object_ref(twins);
    assert_ne!(exile, hand);
    t.pass();
    assert_eq!(t.kind(), K::ResolutionCasts);
    t.act(Action::CastExiledDuringResolution {
        object: exile,
        face: CastFace::Normal,
    });
    t.pay();
    if t.kind() == K::ResolutionCasts {
        t.act(Action::FinishResolutionCasts);
    }
    let spell = t.game().state.stack.last().unwrap();
    assert_eq!(spell.cast.unwrap().method, CastMethod::Madness);
    assert_eq!(spell.mana_value(), 5);
    t.pass();
    assert_eq!(t.game().object_view(twins).zone, Zone::Battlefield);
}
