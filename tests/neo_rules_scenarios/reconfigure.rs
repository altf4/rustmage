//! Reconfigure uses ordinary paid abilities but changes attachment and layer-four rules.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &ActivatedAbility::reconfigure(ManaCost {
        generic: 2,
        colored: [0; 6],
    }),
    ..CardRules::EMPTY
};

const TARGET_ARTIFACT: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 16,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
}));
const ANIMATE: CardRules = CardRules {
    effect: Effect::Spell(
        TARGET_ARTIFACT,
        &[Instruction::AnimateTargets(AnimationSpec {
            artifact: true,
            creature_types: AnimationCreatureTypes::Additional(&["Fox"]),
            base: Some((2, 3)),
            keywords: Keywords::NONE,
            duration: AnimationDuration::Permanent,
        })],
    ),
    ..CardRules::EMPTY
};
const BLANK: CardRules = CardRules {
    effect: Effect::Spell(
        TARGET_ARTIFACT,
        &[Instruction::RemoveTargetAbilitiesUntilEndOfTurn],
    ),
    ..CardRules::EMPTY
};
const OTHER_ATTACH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 16,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
        ]),
        &[Instruction::AttachEquipmentByGroups {
            equipment: 0,
            recipient: 1,
        }],
    ),
    ..CardRules::EMPTY
};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn activate_reconfigure(source: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card: source,
        ability,
        counter_payment: Counters::default(),
    }
}

fn apply_spell(game: &mut Game, name: &str, target: CardId) {
    let spell = put(game, game.state.active, name, Zone::Hand);
    cast(game, spell, Some(Target::Card(target)));
    settle(game);
}

#[test]
fn reconfigure_paid_attach_and_detach_preserve_exact_layers_and_owned_decisions() {
    let _fixture =
        fixture_rules::activate(&[(card("Goldvein Pick"), &EQUIPMENT), (card("Opt"), &ANIMATE)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Goldvein Pick", Zone::Battlefield);
        let target = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        apply_spell(&mut game, "Opt", source);
        assert!(game.object_view(source).has_subtype("Fox"));
        let attach = activate_reconfigure(source, 0);
        let detach = activate_reconfigure(source, 1);
        reject(&mut game, detach.clone());
        game.state.step = Step::End;
        reject(&mut game, attach.clone());
        game.state.step = Step::Main2;
        game.state.objects[source as usize].tapped = true;
        game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
        reject(&mut game, attach.clone());
        game.state.players[player.index()].mana[5] = 4;
        act(&mut game, attach);
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(enemy),
            },
        );
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(source),
            },
        );
        let action = Action::ChooseTarget {
            target: Target::Card(target),
        };
        let snapshot = game.snapshot();
        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let mut branch = game.clone();
        branch.apply_index(player, revision, index).unwrap();
        act(&mut game, action.clone());
        assert_eq!(branch.snapshot(), game.snapshot());
        branch.restore(&snapshot).unwrap();
        assert_eq!(
            branch.apply_index(player, revision, index),
            Err(Error::StaleRevision)
        );
        act(&mut branch, action);
        pay(&mut branch);
        settle(&mut branch);
        let host = branch.object_ref(target);
        assert_eq!(branch.object_view(source).attached_to, Some(host));
        assert_eq!(branch.object_view(source).kinds, 16);
        assert!(branch.object_view(source).has_subtype("Equipment"));
        assert!(!branch.object_view(source).has_subtype("Fox"));
        assert!(branch.object_view(source).tapped);
        assert!(branch.object_view(target).modified);
        assert_eq!(branch.state.players[player.index()].mana[5], 2);
        assert_eq!(game.object_view(source).attached_to, None);
        drop(game);
        act(&mut branch, detach);
        pay(&mut branch);
        settle(&mut branch);
        assert_eq!(branch.object_view(source).attached_to, None);
        assert_eq!(branch.object_view(source).kinds, 17);
        assert!(branch.object_view(source).has_subtype("Fox"));
        assert!(branch.object_view(source).tapped);
        assert!(!branch.object_view(target).modified);
        assert_eq!(branch.state.players[player.index()].mana[5], 0);
    }
}

#[test]
fn reconfigure_external_attachment_survives_blanking_but_later_animation_detaches() {
    let _fixture = fixture_rules::activate(&[
        (card("Goldvein Pick"), &EQUIPMENT),
        (card("Opt"), &ANIMATE),
        (card("Unsummon"), &BLANK),
        (card("Shock"), &OTHER_ATTACH),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Goldvein Pick", Zone::Battlefield);
    let target = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    apply_spell(&mut game, "Opt", source);
    let spell = put(&mut game, player, "Shock", Zone::Hand);
    announce(
        &mut game,
        spell,
        &[Target::Card(source), Target::Card(target)],
    );
    settle(&mut game);
    assert_eq!(game.object_view(source).kinds, 16);
    let mut host_gone = game.clone();
    host_gone.move_object(target, Zone::Graveyard);
    act(&mut host_gone, Action::Pass);
    assert_eq!(host_gone.object_view(source).attached_to, None);
    assert_eq!(host_gone.object_view(source).kinds, 17);

    apply_spell(&mut game, "Unsummon", source);
    reject(&mut game, activate_reconfigure(source, 1));
    assert_eq!(
        game.object_view(source).attached_to,
        Some(game.object_ref(target))
    );
    assert_eq!(game.object_view(source).kinds, 16);
    apply_spell(&mut game, "Opt", source);
    assert_eq!(game.object_view(source).attached_to, None);
    assert_eq!(game.object_view(source).kinds, 17);
    assert!(game.object_view(source).has_subtype("Fox"));
}
