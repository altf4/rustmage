use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    optional_creatures_from_both_graveyards(audit);
    subtype_milled_after_permission(audit);
    one_existing_artifact_gets_an_entry_counter(audit);
    only_nonbasic_land_names_are_offered(audit);
}

fn optional_creatures_from_both_graveyards(audit: &mut Audit) {
    const DISCARD: CardRules = spell(&[Instruction::Discard {
        players: PlayerSet::Each,
        amount: DiscardAmount::Cards(AmountValue::Fixed(1)),
        remember: None,
    }]);
    const RETURN: CardRules = spell(&[Instruction::ChooseGraveyardReturnFromEitherUpTo(2)]);
    let mut t = Deal::new(&["Opt", "Consider", "Bear Cub"])
        .other(&["Grizzly Bears"])
        .rules("Opt", &DISCARD)
        .rules("Consider", &RETURN)
        .start(audit);
    t.resolve("Opt");
    let own = t.id("Bear Cub");
    let opponent = t.id("Grizzly Bears");
    t.act(Action::Discard { card: own });
    t.act(Action::Discard { card: opponent });
    t.resolve("Consider");
    assert_eq!(t.kind(), K::EffectChoice);
    let first = Action::SelectGraveyardReturn {
        object: t.game().object_ref(opponent),
    };
    t.act(first.clone());
    t.reject(first);
    assert_eq!(t.game().object_view(opponent).zone, Zone::Graveyard);
    t.act(Action::SelectGraveyardReturn {
        object: t.game().object_ref(own),
    });
    for id in [own, opponent] {
        let card = t.game().object_view(id);
        assert_eq!(card.zone, Zone::Battlefield);
        assert_eq!(card.controller, P0);
    }
}

fn subtype_milled_after_permission(audit: &mut Audit) {
    const GRANT: CardRules = spell(&[Instruction::GrantOwnGraveyardSpellSubtypeCastThisTurn(
        "Zombie",
    )]);
    const MILL: CardRules = spell(&[Instruction::mill(PlayerSet::Controller, 1)]);
    let mut t = Deal::new(&["Opt", "Consider"])
        .top(&["Walking Corpse"])
        .rules("Opt", &GRANT)
        .rules("Consider", &MILL)
        .start(audit);
    t.resolve("Opt");
    t.resolve("Consider");
    let card = t.id("Walking Corpse");
    let permission = t.game().observe(P0).paid_graveyard_cast_permissions[0];
    assert_eq!(permission.spell_subtype, Some("Zombie"));
    t.act(Action::AnnounceGraveyardPaid {
        object: t.game().object_ref(card),
        permission: permission.id,
        face: CastFace::Normal,
        method: CastMethod::Normal,
        flash_surcharge: false,
    });
    t.finish_payment();
    t.pass();
    assert_eq!(t.game().object_view(card).zone, Zone::Battlefield);
    assert_eq!(
        t.game().observe(P0).paid_graveyard_cast_permissions[0].id,
        permission.id
    );
}

fn one_existing_artifact_gets_an_entry_counter(audit: &mut Audit) {
    const ENTRANT: CardRules = CardRules {
        extras: &CardExtras {
            entry_choice: Some(EntryChoiceKind::PutCounterOnControlledPermanent {
                kinds: 16,
                counter: CounterKind::Phylactery,
            }),
            ..CardExtras::EMPTY
        },
        ..opener(2, 2)
    };
    let mut t = Deal::new(&["Bear Cub", "Arcane Signet"])
        .rules("Bear Cub", &ENTRANT)
        .start(audit);
    t.resolve("Arcane Signet");
    t.resolve("Bear Cub");
    assert_eq!(t.kind(), K::EntryValue);
    let artifact = t.id("Arcane Signet");
    let entrant = t.id("Bear Cub");
    assert_eq!(t.game().object_view(entrant).zone, Zone::Stack);
    t.reject(Action::ChooseEntryValue {
        value: EntryChoiceValue::Declined,
    });
    t.act(Action::ChooseEntryValue {
        value: EntryChoiceValue::Object(t.game().object_ref(artifact)),
    });
    assert_eq!(t.game().counter_count(artifact, CounterKind::Phylactery), 1);
    assert_eq!(t.game().object_view(entrant).zone, Zone::Battlefield);
}

fn only_nonbasic_land_names_are_offered(audit: &mut Audit) {
    const NAMER: CardRules = CardRules {
        effect: Effect::Permanent,
        extras: &CardExtras {
            entry_choice: Some(EntryChoiceKind::NonbasicLandCardName),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Impact Tremors"])
        .rules("Impact Tremors", &NAMER)
        .start(audit);
    t.resolve("Impact Tremors");
    assert_eq!(t.kind(), K::EntryValue);
    let choice = |name| Action::ChooseEntryValue {
        value: EntryChoiceValue::CardName(rustmage::CardName::from_name(name).unwrap()),
    };
    let view = t.game().observe(P0);
    assert_eq!(
        view.entry_value.unwrap().kind,
        EntryChoiceKind::NonbasicLandCardName
    );
    t.reject(choice("Forest"));
    t.reject(choice("Shock"));
    let select = choice("Gateway Plaza");
    let Action::ChooseEntryValue { value } = select else {
        unreachable!();
    };
    t.act(select);
    let id = t.id("Impact Tremors");
    assert_eq!(t.game().object_view(id).entry_choice, Some(value));
}
