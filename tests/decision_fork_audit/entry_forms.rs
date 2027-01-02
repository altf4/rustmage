//! An entry can ask for a value, an object or a name after a private look.
use super::*;
use EntryChoiceKind as E;
use EntryChoiceValue as V;
use rustmage_core::CardName;

// These name filters normally occur in resolving spells. Exercise them
// through the entry continuation itself using the same typed legal domains.
const NONBASIC: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        entry_choice: Some(E::NonbasicCardName),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const NONARTIFACT_NONLAND: CardRules = CardRules {
    extras: &CardExtras {
        entry_choice: Some(E::NonartifactNonlandCardName),
        ..CardExtras::EMPTY
    },
    ..NONBASIC
};
const NONCREATURE_NONLAND: CardRules = CardRules {
    extras: &CardExtras {
        entry_choice: Some(E::NoncreatureNonlandCardName),
        ..CardExtras::EMPTY
    },
    ..NONBASIC
};
const ARTIFACT: CardRules = CardRules {
    extras: &CardExtras {
        entry_choice: Some(E::ArtifactCardName),
        ..CardExtras::EMPTY
    },
    ..NONBASIC
};
const PUBLIC_HAND: CardRules = CardRules {
    extras: &CardExtras {
        entry_choice: Some(E::NonlandNameFromRevealedOpponentHand),
        ..CardExtras::EMPTY
    },
    ..NONBASIC
};

const EXCLUDE_GREEN: CardRules = CardRules {
    effect: Effect::Land,
    extras: &CardExtras {
        entry_choice: Some(E::ColorExcept(ChoiceColor::Green)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const CREATURE: CardRules = CardRules {
    extras: &CardExtras {
        entry_choice: Some(E::CreatureCardName),
        ..CardExtras::EMPTY
    },
    ..NONBASIC
};
const LAND: CardRules = CardRules {
    extras: &CardExtras {
        entry_choice: Some(E::LandCardName),
        ..CardExtras::EMPTY
    },
    ..NONBASIC
};

// An added variant or field requires a played row. The automatically rolled
// number never gives a player a menu. The entry-payment scenario lives in entrants.
macro_rules! entry_cases {
    ($($kind:ident($($field:tt),*) => $name:literal $(with $rules:ident)?),+ $(,)?) => {
        fn label(kind: E) -> &'static str {
            match kind {
                $(E::$kind { $($field: _,)* } => stringify!($kind),)+
                E::RandomNumberRange { minimum: _, maximum: _ } => panic!("automatic roll"),
                E::ReturnControlledNonlandForCounter(_) => "ReturnControlledNonlandForCounter",
                E::CopyCreatureForAttachment => "CopyCreatureForAttachment",
                E::PutCounterOnControlledPermanent { .. } => "PutCounterOnControlledPermanent",
                E::NonbasicLandCardName => "NonbasicLandCardName",
            }
        }
        pub(super) fn exercise(audit: &mut Audit) {
            $(check(
                audit,
                Deal::new(&[$name, "Grizzly Bears"])$(.rules($name, &$rules))?,
                $name,
                stringify!($kind),
            );)+
        }
    };
}

entry_cases! {
    NamedModes(0) => "Hollowmurk Siege",
    NumberRange(minimum, maximum) => "Talion, the Kindly Lord",
    CardName() => "Pithing Needle",
    NonlandCardName() => "Skyseer's Chariot",
    NonbasicCardName() => "Bear Cub" with NONBASIC,
    CreatureCardName() => "Bear Cub" with CREATURE,
    ArtifactCardName() => "Bear Cub" with ARTIFACT,
    NonartifactNonlandCardName() => "Bear Cub" with NONARTIFACT_NONLAND,
    NoncreatureNonlandCardName() => "Bear Cub" with NONCREATURE_NONLAND,
    CardNameAfterOpponentHand() => "Sorcerous Spyglass",
    NonlandNameFromRevealedOpponentHand() => "Bear Cub" with PUBLIC_HAND,
    NoncreatureCardTypeAfterOpponentHand() => "Arachne, Psionic Weaver",
    NonlandNoncreatureCardType() => "Stenn, Paranoid Partisan",
    AnyCardType() => "Umori, the Collector",
    ManaValueParity() => "Lavabrink Venturer",
    LandCardName() => "Hill Giant" with LAND,
    Color() => "Mirage Mesa",
    ColorExcept(0) => "Shimmerdrift Vale" with EXCLUDE_GREEN,
    BasicLandType() => "Thran Portal",
    CreatureType() => "Adaptive Automaton",
    CreatureTypes(0) => "Dawn-Blessed Pennant",
    PlaneswalkerType() => "Deification",
    OtherControlledCreature() => "Tyrannical Pitlord",
    OptionalNonlandPermanent() => "Scheming Fence",
}

#[track_caller]
fn check(audit: &mut Audit, deal: Deal, name: &str, expected: &str) {
    const BEAR: CardRules = opener(2, 2);
    let mut t = deal
        .other(&["Shock"])
        .rules("Grizzly Bears", &BEAR)
        .start(audit);
    let id = t.id(name);
    if named(name).is_land() {
        t.land(name);
    } else {
        t.announce(name);
        t.finish_payment();
        t.pass();
    }
    assert_eq!(t.kind(), K::EntryValue, "{name}");
    let view = t.game().observe(P0);
    let entry = view.entry_value.unwrap();
    assert_eq!(entry.card, named(name));
    assert_eq!(label(entry.kind), expected);
    let private = matches!(
        entry.kind,
        E::CardNameAfterOpponentHand | E::NoncreatureCardTypeAfterOpponentHand
    );
    let revealed = entry.kind == E::NonlandNameFromRevealedOpponentHand;
    assert_eq!(entry.opponent_hand.is_some(), private || revealed);
    if let Some(hand) = entry.opponent_hand {
        assert!(
            hand.iter()
                .any(|o| o.owner == P1 && o.card == named("Shock"))
        );
        assert_eq!(
            t.game()
                .observe(P1)
                .entry_value
                .unwrap()
                .opponent_hand
                .is_some(),
            revealed
        );
    }

    let value = match entry.kind {
        E::CardName
        | E::NonlandCardName
        | E::NonbasicCardName
        | E::NonartifactNonlandCardName
        | E::NoncreatureNonlandCardName
        | E::CardNameAfterOpponentHand
        | E::NonlandNameFromRevealedOpponentHand => {
            V::CardName(CardName::from_name("Shock").unwrap())
        }
        E::CreatureCardName => V::CardName(CardName::from_name("Grizzly Bears").unwrap()),
        E::LandCardName => V::CardName(CardName::from_name("Forest").unwrap()),
        E::ArtifactCardName => V::CardName(CardName::from_name("Mind Stone").unwrap()),
        E::NoncreatureCardTypeAfterOpponentHand => V::CardType(NoncreatureCardType::Instant),
        E::OtherControlledCreature | E::OptionalNonlandPermanent => {
            V::Object(t.game().object_ref(t.id("Grizzly Bears")))
        }
        _ => view
            .actions
            .iter()
            .find_map(|a| match a {
                Action::ChooseEntryValue { value } => Some(*value),
                _ => None,
            })
            .unwrap(),
    };
    assert!(entry.kind.matches(value));
    t.act(Action::ChooseEntryValue { value });
    assert_eq!(t.game().object_view(id).entry_choice, Some(value), "{name}");
    if revealed {
        for viewer in [P0, P1] {
            let view = t.game().observe(viewer);
            assert!(
                view.known_hand
                    .contains(&t.game().object_ref(t.id("Shock")))
            );
        }
    }
    if private {
        // The immediately following fork must still explain the earlier look,
        // even though the current view can no longer inspect the hand.
        let after = t.game().observe(P0);
        assert!(after.entry_value.is_none());
        assert!(
            !after
                .objects
                .iter()
                .any(|o| o.owner == P1 && o.zone == Zone::Hand)
        );
        t.act(Action::Pass);
    }
}
