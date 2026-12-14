//! Controlled exile subsets and the exact return and attachment effects they create.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, object, one};
use rustmage_core::cards::*;
use rustmage_core::engine::ability_world::CharacteristicWorld;
use rustmage_core::engine::funding::{FundingGoal, FundingState};
use rustmage_core::engine::*;

const PROTECTOR: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ExileControlledUntilSourceLeaves {
                excluded_subtype: Some("Angel"),
            },
            players: PlayerSet::Controller,
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 1,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
            amount: 0,
            optional_skip: None,
        }],
    }],
    ..CardRules::EMPTY
};
const PROTECTED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::PROTECTION_EVERYTHING,
    ..CardRules::EMPTY
};
const CHANGELING: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::CHANGELING,
    ..CardRules::EMPTY
};

const STEAL: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::GainControlUntilEndTurn],
    ),
    ..CardRules::EMPTY
};
const BLINK: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::BlinkImmediately {
            counter: None,
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};

fn reach(g: &mut Game, wanted: &Action) {
    for _ in 0..18 {
        if g.legal_actions().contains(wanted) {
            return;
        }
        assert_eq!(g.state.pending, Pending::Priority, "missing {wanted:?}");
        act(g, Action::Pass);
    }
    panic!("missing {wanted:?}");
}
fn select(g: &Game, id: CardId) -> Action {
    Action::ChooseEffectObject {
        object: g.object_ref(id),
    }
}

#[test]
fn chosen_nontargeted_subset_returns_together_to_owners_while_tokens_and_counters_stay_gone() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Serra Angel").unwrap(), &PROTECTOR),
        (Card::from_name("Grizzly Bears").unwrap(), &PROTECTED),
        (Card::from_name("Savannah Lions").unwrap(), &CHANGELING),
        (Card::from_name("Divination").unwrap(), &STEAL),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let protected = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let borrowed = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let opposing = put(&mut g, p.other(), "Llanowar Elves", Zone::Battlefield);
    let changeling = put(&mut g, p, "Savannah Lions", Zone::Battlefield);
    let take = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, take, Some(Target::Card(borrowed)));
    settle(&mut g);
    assert_eq!(g.object_view(borrowed).controller, p);
    g.add_counter(protected, CounterKind::PlusOne, 2);
    let generate = put(&mut g, p, "Dragon Fodder", Zone::Hand);
    cast(&mut g, generate, None);
    settle(&mut g);
    let tokens: Vec<_> = g
        .observe(p)
        .objects
        .iter()
        .filter(|o| o.zone == Zone::Battlefield && o.is_token())
        .map(|o| o.id)
        .collect();
    assert_eq!(tokens.len(), 2);
    let source = put(&mut g, p, "Serra Angel", Zone::Hand);
    cast(&mut g, source, None);
    reach(&mut g, &Action::FinishEffectChoice);
    for invalid in [source, opposing, changeling] {
        let choice = select(&g, invalid);
        reject(&mut g, choice);
    }
    let saved = g.snapshot();
    let mut none = g.clone();
    act(&mut none, Action::FinishEffectChoice);
    settle(&mut none);
    assert!(none.state.exile_links.is_empty());
    assert_eq!(none.object_view(protected).counters.plus_one, 2);
    let first = select(&g, protected);
    let index = g.legal_actions().iter().position(|a| a == &first).unwrap();
    none.restore(&saved).unwrap();
    none.apply_index(p, none.revision(), index).unwrap();
    act(&mut g, first);
    assert_eq!(g.snapshot(), none.snapshot());
    for id in [borrowed, tokens[0]] {
        let pick = select(&g, id);
        act(&mut g, pick);
    }
    assert_eq!(g.object_view(protected).zone, Zone::Battlefield);
    act(&mut g, Action::FinishEffectChoice);
    settle(&mut g);
    for id in [protected, borrowed] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
        assert!(
            g.state
                .exile_links
                .iter()
                .any(|l| l.exiled == g.object_ref(id) && l.source == g.object_ref(source))
        );
    }
    assert!(g.on_battlefield(tokens[1]));
    let bounce = put(&mut g, p, "Unsummon", Zone::Hand);
    cast(&mut g, bounce, Some(Target::Card(source)));
    settle(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Hand);
    assert_eq!(
        (
            g.object_view(protected).zone,
            g.object_view(protected).counters.plus_one
        ),
        (Zone::Battlefield, 0)
    );
    assert_eq!(
        (
            g.object_view(borrowed).zone,
            g.object_view(borrowed).controller
        ),
        (Zone::Battlefield, p.other())
    );
    assert!(g.state.exile_links.is_empty());
    assert_eq!(
        g.observe(p)
            .objects
            .iter()
            .filter(|o| o.zone == Zone::Battlefield && o.is_token())
            .count(),
        1
    );
}

#[test]
fn leaving_and_returning_before_the_entry_trigger_resolves_does_not_exile_anything() {
    let _scope = fixture_rules::activate(&[
        (Card::from_name("Serra Angel").unwrap(), &PROTECTOR),
        (Card::from_name("Unsummon").unwrap(), &BLINK),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let candidate = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let angel = put(&mut g, p, "Serra Angel", Zone::Hand);
    cast(&mut g, angel, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let first = g.object_ref(angel);
    let flicker = put(&mut g, p, "Unsummon", Zone::Hand);
    cast(&mut g, flicker, Some(Target::Card(angel)));
    reach(&mut g, &Action::FinishEffectChoice);
    assert_ne!(g.object_ref(angel), first);
    // Decline the fresh incarnation's trigger. The first incarnation's trigger cannot exile.
    act(&mut g, Action::FinishEffectChoice);
    settle(&mut g);
    assert!(g.on_battlefield(candidate));
    assert!(g.state.exile_links.is_empty());
}

const DOUBLE_GREEN: Mana = [0, 0, 0, 0, 2, 0];
const LAND_AURA: LandAuraSpec = LandAuraSpec {
    land_type: BasicLandType::Forest,
    mana: DOUBLE_GREEN,
    activation: 0,
};
const TROLL: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCreatureDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSourceAsLandAura(&LAND_AURA)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        once_per_turn: false,
        sorcery: false,
        exhaust: false,
        cost: ActivationCost {
            tap: true,
            sacrifice: true,
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card::DrakeToken,
            amount: 1,
            tapped: true,
        }],
    }],
    extras: &CardExtras {
        self_granted_activation_templates: &[0],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const INACCESSIBLE_FOREST: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::PROTECTION_EVERYTHING,
    ..CardRules::EMPTY
};
const REENTER_GRAVEYARD: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::ReturnToHand,
            Instruction::DiscardHand(PlayerSet::Controller),
        ],
    ),
    ..CardRules::EMPTY
};
const TOKEN_COPY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::CreateCopyToken {
            subject: Subject::Targets,
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};
const STEAL_LAND: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(2)),
        &[Instruction::GainControl {
            subject: Subject::Targets,
            controller: PlayerSet::Controller,
        }],
    ),
    ..CardRules::EMPTY
};
const COPY_CHANGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(object(1)),
            TargetSpec::one(TargetRule::Grouped {
                base: &object(1 | 32),
                constraint: TargetGroupConstraint::OtherThanGroup(0),
            }),
        ]),
        &[Instruction::CopyTargetGroupsForIncarnation {
            recipient: 0,
            blueprint: 1,
        }],
    ),
    ..CardRules::EMPTY
};
const BLANK_PERMANENT: CardRules = CardRules {
    effect: Effect::Aura(one(object(0))),
    aura: Some(AuraSpec {
        kinds: 0,
        relation: -1,
        bonus: EquipmentSpec {
            keywords: Keywords::NONE,
            stats: Stats {
                power: 0,
                toughness: 0,
            },
        },
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::RemoveAttachedAbilities],
    }],
    ..CardRules::EMPTY
};
fn choose_host(game: &mut Game, id: CardId) {
    let action = Action::ChooseAuraAttachment {
        object: game.object_ref(id),
    };
    reach(game, &action);
    act(game, action);
    settle(game);
}
fn destroy_creature(game: &mut Game, id: CardId) {
    let player = game.actor().unwrap();
    let removal = put(game, player, "Murder", Zone::Hand);
    cast(game, removal, Some(Target::Card(id)));
}
fn land_ability(game: &Game, source: CardId) -> Action {
    Action::AnnounceReturnedAuraAbility {
        grantor: game.object_ref(source),
    }
}
fn land_mana(game: &Game, aura: CardId, land: CardId) -> Action {
    Action::TapGrantedMana {
        card: land,
        grantor: game.object_ref(aura),
        production: DOUBLE_GREEN,
    }
}
#[test]
fn stolen_creature_returns_to_its_last_controller_as_an_aura_and_only_the_chosen_land_gains_both_abilities()
 {
    let _scope = fixture_rules::activate(&[
        (Card::from_name("Grizzly Bears").unwrap(), &TROLL),
        (Card::from_name("Divination").unwrap(), &STEAL),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Forest", Zone::Battlefield);
    let other = put(&mut g, p, "Forest", Zone::Battlefield);
    let their = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let wrong = put(&mut g, p, "Plains", Zone::Battlefield);
    let body = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let take = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, take, Some(Target::Card(body)));
    settle(&mut g);
    assert_eq!(g.object_view(body).controller, p);
    let original = g.object_ref(body);
    destroy_creature(&mut g, body);
    let action = Action::ChooseAuraAttachment {
        object: g.object_ref(host),
    };
    reach(&mut g, &action);
    assert_eq!(g.actor(), Some(p));
    assert_eq!(g.object_view(body).zone, Zone::Graveyard);
    for invalid in [their, wrong] {
        let wrong_choice = Action::ChooseAuraAttachment {
            object: g.object_ref(invalid),
        };
        reject(&mut g, wrong_choice);
    }
    let saved = g.snapshot();
    let mut branch = g.clone();
    let alternative = Action::ChooseAuraAttachment {
        object: g.object_ref(other),
    };
    act(&mut branch, alternative);
    settle(&mut branch);
    assert_eq!(
        branch.object_view(body).attached_to,
        Some(branch.object_ref(other))
    );
    branch.restore(&saved).unwrap();
    let idx = branch
        .legal_actions()
        .iter()
        .position(|choice| choice == &action)
        .unwrap();
    branch.apply_index(p, branch.revision(), idx).unwrap();
    act(&mut g, action);
    assert_eq!(branch.snapshot(), g.snapshot());
    settle(&mut g);
    let aur = g.object_view(body);
    assert_ne!(aur.reference, original);
    assert_eq!(
        (aur.owner, aur.controller, aur.kinds, aur.attached_to),
        (p.other(), p, 32, Some(g.object_ref(host)))
    );
    assert!(
        aur.has_subtype("Aura")
            && !aur.has_subtype("Bear")
            && aur.keywords.contains(Keywords::TRAMPLE)
    );
    let mana = land_mana(&g, body, host);
    let activate = land_ability(&g, body);
    assert!(g.legal_actions().contains(&mana));
    assert!(g.legal_actions().contains(&activate));
    let wrong_mana = land_mana(&g, body, other);
    reject(&mut g, wrong_mana);
    let mut paid = g.clone();
    let prior = paid.state.players[p.index()].mana;
    act(&mut paid, mana);
    assert!(paid.object_view(host).tapped);
    assert_eq!(paid.state.players[p.index()].mana[4], prior[4] + 2);
    reject(&mut paid, activate.clone());
    let goal = FundingGoal {
        actor: p,
        required: DOUBLE_GREEN,
        generic: 0,
        reserve: None,
        source: None,
    };
    let simulated = FundingState::from_game(&g, &goal);
    assert!(
        simulated
            .granted_mana(host)
            .iter()
            .any(|grant| grant.source == g.object_ref(body)
                && grant.production == ManaProduction::Fixed(DOUBLE_GREEN))
    );
    assert!(
        simulated.cost_departures(&[g.object_ref(body)], Zone::Graveyard, &mut |after| {
            assert!(
                !after
                    .granted_mana(host)
                    .iter()
                    .any(|grant| grant.source == g.object_ref(body))
            );
            true
        })
    );
    g.state.players[p.index()].mana = [0; 6];
    g.state.objects[other as usize].tapped = true;
    g.state.objects[wrong as usize].tapped = true;
    reject(&mut g, activate.clone());
    g.state.players[p.index()].mana[5] = 1;
    act(&mut g, activate);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana[5], 0);
    assert_eq!(g.object_view(host).zone, Zone::Graveyard);
    assert_eq!(g.object_view(body).zone, Zone::Graveyard);
    assert!(g.object_view(body).has_subtype("Bear"));
    assert!(g.on_battlefield(other));
    let tokens: Vec<_> = g
        .observe(p)
        .objects
        .into_iter()
        .filter(|object| object.zone == Zone::Battlefield && object.is_token())
        .collect();
    assert_eq!(tokens.len(), 1);
    assert_eq!(
        (tokens[0].card, tokens[0].controller, tokens[0].tapped),
        (Card::DrakeToken, p, true)
    );
}

#[test]
fn impossible_or_superseded_graveyard_returns_leave_the_exact_physical_card_alone() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Grizzly Bears").unwrap(), &TROLL),
        (Card::Forest, &INACCESSIBLE_FOREST),
    ]);
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Forest", Zone::Battlefield);
    put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let body = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    destroy_creature(&mut g, body);
    settle(&mut g);
    assert_eq!(g.object_view(body).zone, Zone::Graveyard);
    assert!(g.state.stack.is_empty());

    drop(_rules);
    let _scope = fixture_rules::activate(&[
        (Card::from_name("Grizzly Bears").unwrap(), &TROLL),
        (Card::from_name("Unsummon").unwrap(), &REENTER_GRAVEYARD),
    ]);
    let mut second = scenario(p);
    put(&mut second, p, "Forest", Zone::Battlefield);
    let body = put(&mut second, p, "Grizzly Bears", Zone::Battlefield);
    destroy_creature(&mut second, body);
    act(&mut second, Action::Pass);
    act(&mut second, Action::Pass);
    assert_eq!(second.object_view(body).zone, Zone::Graveyard);
    assert_eq!(second.state.stack.len(), 1);
    let old = second.object_ref(body);
    // Move it away and back before the trigger resolves. Location alone is insufficient.
    let reset = put(&mut second, p, "Unsummon", Zone::Hand);
    cast(&mut second, reset, Some(Target::Card(body)));
    let discard = Action::Discard { card: body };
    reach(&mut second, &discard);
    act(&mut second, discard);
    settle(&mut second);
    assert_ne!(second.object_ref(body), old);
    assert_eq!(second.object_view(body).zone, Zone::Graveyard);
}
#[test]
fn a_different_physical_copy_keeps_its_own_face_and_the_granted_abilities_are_not_copiable() {
    const PROTECTED_FROM_GREEN: CardRules = CardRules {
        keywords: Keywords::PROTECTION_GREEN,
        ..INACCESSIBLE_FOREST
    };
    let _rules = fixture_rules::activate(&[
        (Card::Forest, &PROTECTED_FROM_GREEN),
        (Card::from_name("Grizzly Bears").unwrap(), &TROLL),
        (Card::Divination, &COPY_CHANGE),
        (Card::from_name("Pacifism").unwrap(), &BLANK_PERMANENT),
        (Card::from_name("Unsummon").unwrap(), &STEAL_LAND),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let forest = put(&mut g, p, "Forest", Zone::Battlefield);
    let body = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let copy = put(&mut g, p, "Serra Angel", Zone::Battlefield);
    let second = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    announce(&mut g, spell, &[Target::Card(copy), Target::Card(body)]);
    settle(&mut g);
    assert!(g.object_view(copy).keywords.contains(Keywords::TRAMPLE));
    destroy_creature(&mut g, copy);
    choose_host(&mut g, forest);
    let returned = g.object_view(copy);
    assert_eq!(returned.card, Card::from_name("Serra Angel").unwrap());
    assert_eq!(returned.kinds, 32);
    assert_eq!(
        returned.colors,
        Card::from_name("Serra Angel").unwrap().colors()
    );
    assert!(g.legal_actions().contains(&land_mana(&g, copy, forest)));
    let mut green = g.clone();
    destroy_creature(&mut green, body);
    settle(&mut green);
    assert_eq!(green.object_view(body).zone, Zone::Graveyard);
    assert!(returned.keywords.contains(Keywords::FLYING) && returned.has_subtype("Aura"));
    assert!(!returned.has_subtype("Angel") && !returned.keywords.contains(Keywords::TRAMPLE));
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    announce(&mut g, spell, &[Target::Card(second), Target::Card(copy)]);
    settle(&mut g);
    assert!(g.is_creature(second) && g.object_view(second).has_subtype("Angel"));
    assert!(g.object_view(second).keywords.contains(Keywords::FLYING));
    let via_copy = land_ability(&g, second);
    reject(&mut g, via_copy);
    let mut blank_land = g.clone();
    let suppress = put(&mut blank_land, p, "Pacifism", Zone::Hand);
    cast(&mut blank_land, suppress, Some(Target::Card(forest)));
    settle(&mut blank_land);
    assert!(blank_land.on_battlefield(copy));
    let mana = land_mana(&blank_land, copy, forest);
    let ability = land_ability(&blank_land, copy);
    reject(&mut blank_land, mana);
    reject(&mut blank_land, ability);
    let mut stolen_land = g.clone();
    act(&mut stolen_land, Action::Pass);
    let take = put(&mut stolen_land, p.other(), "Unsummon", Zone::Hand);
    cast(&mut stolen_land, take, Some(Target::Card(forest)));
    settle(&mut stolen_land);
    assert_eq!(stolen_land.object_view(forest).controller, p.other());
    assert_eq!(stolen_land.object_view(copy).zone, Zone::Graveyard);

    let mut blank_aura = g.clone();
    let suppress = put(&mut blank_aura, p, "Pacifism", Zone::Hand);
    cast(&mut blank_aura, suppress, Some(Target::Card(copy)));
    settle(&mut blank_aura);
    assert_eq!(blank_aura.object_view(copy).zone, Zone::Graveyard);
    // The Forest's activation uses the dead copy's granting definition, including its factory.
    let activation = land_ability(&g, copy);
    act(&mut g, activation);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(copy).zone, Zone::Graveyard);
    assert_eq!(g.object_view(forest).zone, Zone::Graveyard);
    assert!(
        g.observe(p)
            .objects
            .iter()
            .any(|object| object.zone == Zone::Battlefield
                && object.card == Card::DrakeToken
                && object.tapped)
    );
}

#[test]
fn a_token_copy_dies_as_a_creature_but_cannot_return_as_an_aura() {
    let _scope = fixture_rules::activate(&[
        (Card::from_name("Grizzly Bears").unwrap(), &TROLL),
        (Card::Divination, &TOKEN_COPY),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let forest = put(&mut g, p, "Forest", Zone::Battlefield);
    let body = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(body)));
    settle(&mut g);
    let copy = g
        .observe(p)
        .objects
        .into_iter()
        .find(|object| object.zone == Zone::Battlefield && object.is_token())
        .unwrap();
    assert!(copy.keywords.contains(Keywords::TRAMPLE));
    destroy_creature(&mut g, copy.id);
    settle(&mut g);
    assert!(!g.on_battlefield(copy.id));
    assert!(g.on_battlefield(body) && g.is_creature(body));
    assert!(!g.is_enchanted(forest));
}
